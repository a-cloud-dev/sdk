use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use postgres::Client;
use postgres::types::{FromSql, ToSql, Type};

use crate::host::{Fault, FaultKind, Host, Level, Rows, SettingValue};
use crate::{Actor, Kind, Person, Value};

const MAX_ROWS: usize = 5000;
const MAX_RESULT_BYTES: usize = 512 * 1024;

type Answer<T> = std::result::Result<T, Fault>;

#[derive(Clone, Copy, PartialEq)]
enum Transaction {
    None,
    Open,
    Failed,
}

pub(super) struct State {
    client: Client,
    transaction: Transaction,
    pub(super) actor: Actor,
    pub(super) settings: BTreeMap<String, SettingValue>,
    pub(super) log: Vec<String>,
}

impl State {
    pub(super) fn new(client: Client, actor: Actor) -> Self {
        Self {
            client,
            transaction: Transaction::None,
            actor,
            settings: BTreeMap::new(),
            log: Vec::new(),
        }
    }

    fn command(&mut self, command: &str) -> Answer<()> {
        self.client.batch_execute(command).map_err(refused)
    }
}

fn refused(error: postgres::Error) -> Fault {
    let Some(found) = error.as_db_error() else {
        return Fault::new(FaultKind::Unavailable, error.to_string());
    };
    let code = found.code().code();
    let kind = match code {
        "23505" | "23503" | "40001" | "40P01" => FaultKind::Conflict,
        "57014" | "55P03" | "25P03" => FaultKind::Limit,
        "42501" => FaultKind::Denied,
        "53100" | "53200" | "53300" | "53400" | "54000" => FaultKind::Limit,
        _ if code.starts_with("22") || code.starts_with("23") => FaultKind::Invalid,
        _ if code.starts_with("42") || code.starts_with("0A") => FaultKind::Invalid,
        _ => FaultKind::Unavailable,
    };
    Fault::new(kind, found.message())
}

fn parameter(value: Value) -> (Box<dyn ToSql + Sync>, Type) {
    match value {
        Value::Null(kind) => null(kind),
        Value::Boolean(found) => (Box::new(found), Type::BOOL),
        Value::Int32(found) => (Box::new(found), Type::INT4),
        Value::Int64(found) => (Box::new(found), Type::INT8),
        Value::Double(found) => (Box::new(found), Type::FLOAT8),
        Value::Text(found) => (Box::new(found), Type::TEXT),
        Value::Bytes(found) => (Box::new(found), Type::BYTEA),
    }
}

fn null(kind: Kind) -> (Box<dyn ToSql + Sync>, Type) {
    match kind {
        Kind::Boolean => (Box::new(None::<bool>), Type::BOOL),
        Kind::Int32 => (Box::new(None::<i32>), Type::INT4),
        Kind::Int64 => (Box::new(None::<i64>), Type::INT8),
        Kind::Double => (Box::new(None::<f64>), Type::FLOAT8),
        Kind::Text => (Box::new(None::<String>), Type::TEXT),
        Kind::Bytes => (Box::new(None::<Vec<u8>>), Type::BYTEA),
    }
}

fn read<'a, T: FromSql<'a>>(
    row: &'a postgres::Row,
    at: usize,
    kind: Kind,
    make: impl FnOnce(T) -> Value,
) -> Answer<Value> {
    let found: Option<T> = row.try_get(at).map_err(refused)?;
    Ok(found.map_or(Value::Null(kind), make))
}

fn column(row: &postgres::Row, at: usize) -> Answer<Value> {
    let found = row.columns()[at].type_();
    match *found {
        Type::BOOL => read(row, at, Kind::Boolean, Value::Boolean),
        Type::INT4 => read(row, at, Kind::Int32, Value::Int32),
        Type::INT8 => read(row, at, Kind::Int64, Value::Int64),
        Type::FLOAT8 => read(row, at, Kind::Double, Value::Double),
        Type::TEXT => read(row, at, Kind::Text, Value::Text),
        Type::BYTEA => read(row, at, Kind::Bytes, Value::Bytes),
        _ => Err(Fault::new(
            FaultKind::Invalid,
            format!("the result type {found} is not supported"),
        )),
    }
}

fn size(value: &Value) -> usize {
    8 + match value {
        Value::Null(_) => 0,
        Value::Boolean(_) => 1,
        Value::Int32(_) => 4,
        Value::Int64(_) | Value::Double(_) => 8,
        Value::Text(text) => text.len(),
        Value::Bytes(bytes) => bytes.len(),
    }
}

fn collect(found: &[postgres::Row]) -> Answer<Rows> {
    if found.len() > MAX_ROWS {
        return Err(Fault::new(FaultKind::Limit, "too many rows in one answer"));
    }
    let mut bytes = 0;
    let mut rows = Vec::with_capacity(found.len());
    for row in found {
        let values = (0..row.len())
            .map(|at| column(row, at))
            .collect::<Answer<Vec<_>>>()?;
        bytes += values.iter().map(size).sum::<usize>();
        rows.push(values);
    }
    if bytes > MAX_RESULT_BYTES {
        return Err(Fault::new(FaultKind::Limit, "too many bytes in one answer"));
    }
    Ok(Rows { rows })
}

pub(super) struct PostgresHost(pub(super) Rc<RefCell<State>>);

impl Host for PostgresHost {
    fn query(&mut self, statement: &str, parameters: Vec<Value>) -> Answer<Rows> {
        let mut state = self.0.borrow_mut();
        if state.transaction == Transaction::Failed {
            let message = "an earlier statement failed";
            return Err(Fault::new(FaultKind::Conflict, message));
        }
        let parameters: Vec<_> = parameters.into_iter().map(parameter).collect();
        let typed: Vec<(&(dyn ToSql + Sync), Type)> = parameters
            .iter()
            .map(|(value, kind)| (value.as_ref(), kind.clone()))
            .collect();
        match state.client.query_typed(statement, &typed) {
            Ok(found) => collect(&found),
            Err(error) => {
                if state.transaction == Transaction::Open {
                    state.transaction = Transaction::Failed;
                }
                Err(refused(error))
            }
        }
    }

    fn begin(&mut self) -> Answer<()> {
        let mut state = self.0.borrow_mut();
        state.command("BEGIN")?;
        state.transaction = Transaction::Open;
        Ok(())
    }

    fn commit(&mut self) -> Answer<()> {
        let mut state = self.0.borrow_mut();
        let failed = state.transaction == Transaction::Failed;
        state.transaction = Transaction::None;
        if failed {
            state.command("ROLLBACK")?;
            let message = "a statement failed, nothing was saved";
            return Err(Fault::new(FaultKind::Conflict, message));
        }
        state.command("COMMIT")
    }

    fn rollback(&mut self) -> Answer<()> {
        let mut state = self.0.borrow_mut();
        state.transaction = Transaction::None;
        state.command("ROLLBACK")
    }

    fn actor(&mut self) -> Answer<Actor> {
        Ok(self.0.borrow().actor.clone())
    }

    fn people(&mut self, ids: &[String]) -> Answer<Vec<Person>> {
        let actor = self.0.borrow().actor.clone();
        let known = ids.iter().filter(|id| **id == actor.id);
        Ok(known
            .map(|id| Person {
                id: id.clone(),
                name: actor.name.clone(),
            })
            .collect())
    }

    fn setting(&mut self, name: &str) -> Answer<Option<SettingValue>> {
        Ok(self.0.borrow().settings.get(name).cloned())
    }

    fn log(&mut self, level: Level, message: &str, fields: &[(&str, &str)]) {
        let fields: String = fields
            .iter()
            .map(|(key, value)| format!(" {key}={value}"))
            .collect();
        let line = format!("{level:?} {message}{fields}");
        self.0.borrow_mut().log.push(line);
    }
}
