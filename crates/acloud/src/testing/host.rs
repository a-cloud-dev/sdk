use std::any::Any;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use postgres::Client;
use postgres::types::{FromSql, ToSql, Type};

use super::calls::Calls;
use super::raw::{self, Raw};
use super::stand_ins::{Local, asked_people};
use crate::host::{
    Connections, Fault, FaultKind, Host, Level, Mailing, Rows, Services, SettingValue,
};
use crate::sharing::{Grantee, Held, PersonActions, Resource, Share};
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
    savepoints: u32,
    pub(super) actor: Actor,
    pub(super) caller: Option<String>,
    pub(super) settings: BTreeMap<String, SettingValue>,
    pub(super) cloud_address: String,
    pub(super) log: Vec<String>,
    pub(super) calls: Calls,
    /// Code of a connection runs, which has no database.
    pub(super) is_in_part: bool,
}

impl State {
    pub(super) fn new(client: Client, actor: Actor) -> Self {
        Self {
            client,
            transaction: Transaction::None,
            savepoints: 0,
            actor,
            caller: None,
            settings: BTreeMap::new(),
            cloud_address: "https://cloud.example.test".to_owned(),
            log: Vec::new(),
            calls: Calls::default(),
            is_in_part: false,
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
        Value::Uuid(found) => (Box::new(Raw::uuid(&found)), Type::UUID),
        Value::Json(found) => (Box::new(Raw::json(&found)), Type::JSONB),
        Value::Timestamp(found) => (Box::new(Raw::timestamp(found)), Type::TIMESTAMPTZ),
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
        Kind::Uuid => (Box::new(Raw(None)), Type::UUID),
        Kind::Json => (Box::new(Raw(None)), Type::JSONB),
        Kind::Timestamp => (Box::new(Raw(None)), Type::TIMESTAMPTZ),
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

fn raw(
    row: &postgres::Row,
    at: usize,
    kind: Kind,
    decode: fn(&[u8]) -> Option<Value>,
) -> Answer<Value> {
    let found: Option<raw::Found<'_>> = row.try_get(at).map_err(refused)?;
    match found {
        None => Ok(Value::Null(kind)),
        Some(raw::Found(bytes)) => {
            decode(bytes).ok_or_else(|| Fault::new(FaultKind::Invalid, "the value cannot be read"))
        }
    }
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
        Type::UUID => raw(row, at, Kind::Uuid, raw::read_uuid),
        Type::JSONB => raw(row, at, Kind::Json, raw::read_jsonb),
        Type::JSON => raw(row, at, Kind::Json, raw::read_text),
        Type::TIMESTAMPTZ | Type::TIMESTAMP => raw(row, at, Kind::Timestamp, raw::read_timestamp),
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
        Value::Uuid(text) | Value::Json(text) => text.len(),
        Value::Timestamp(_) => 8,
    }
}

fn collect(found: &[postgres::Row]) -> Answer<Rows> {
    if found.len() > MAX_ROWS {
        let message = "the result has more than 5,000 rows, the most one statement may answer";
        return Err(Fault::new(FaultKind::Limit, message));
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
        let message = "the result has more than 512 KiB, the most one statement may answer";
        return Err(Fault::new(FaultKind::Limit, message));
    }
    Ok(Rows { rows })
}

pub(super) struct PostgresHost {
    pub(super) state: Rc<RefCell<State>>,
    pub(super) services: Local,
}

type Typed<'a> = [(&'a (dyn ToSql + Sync), Type)];

impl PostgresHost {
    /// The stand-ins, told who the plugin is asking for.
    fn acting(&mut self) -> &mut Local {
        let (actor, is_called) = {
            let state = self.state.borrow();
            (state.actor.clone(), state.caller.is_some())
        };
        let mut held = self.services.0.borrow_mut();
        held.is_called = is_called;
        (held.acting, held.acting_name) = (actor.id, actor.name);
        drop(held);
        &mut self.services
    }

    /// Refuses a statement the server would not run, before it reaches the
    /// database.
    fn admit(statement: &str) -> Answer<()> {
        let refused = |found: acloud_gate::Refused| {
            let kind = if found.is_limit {
                FaultKind::Limit
            } else {
                FaultKind::Invalid
            };
            Fault::new(kind, found.message)
        };
        acloud_gate::statement(statement)
            .map(|_| ())
            .map_err(refused)
    }

    /// Runs one statement and marks the transaction as failed if it fails.
    fn run<T>(
        &mut self,
        parameters: Vec<Value>,
        work: impl FnOnce(&mut Client, &Typed<'_>) -> std::result::Result<T, postgres::Error>,
    ) -> Answer<T> {
        let mut state = self.state.borrow_mut();
        if state.transaction == Transaction::Failed {
            let message = "an earlier statement failed";
            return Err(Fault::new(FaultKind::Conflict, message));
        }
        let parameters: Vec<_> = parameters.into_iter().map(parameter).collect();
        let typed: Vec<(&(dyn ToSql + Sync), Type)> = parameters
            .iter()
            .map(|(value, kind)| (value.as_ref(), kind.clone()))
            .collect();
        work(&mut state.client, &typed).map_err(|error| {
            if state.transaction == Transaction::Open {
                state.transaction = Transaction::Failed;
            }
            refused(error)
        })
    }
}

/// The words of the server.
const NO_DATA: &str = "a connection has no data of its own: write a #[step] function and await it";
const MAX_SAVEPOINTS: u32 = 16;

impl Host for PostgresHost {
    fn platform_call(&mut self) -> Answer<()> {
        let mut state = self.state.borrow_mut();
        if state.is_in_part {
            return Err(Fault::new(FaultKind::Invalid, NO_DATA));
        }
        state.calls.platform()
    }

    fn connections(&mut self) -> Option<&mut dyn Connections> {
        Some(&mut self.services)
    }

    fn plugin_call(&mut self) -> Answer<()> {
        self.state.borrow_mut().calls.plugin()
    }

    fn query(&mut self, statement: &str, parameters: Vec<Value>) -> Answer<Rows> {
        Self::admit(statement)?;
        self.run(parameters, |client, typed| {
            client.query_typed(statement, typed)
        })
        .and_then(|found| collect(&found))
    }

    fn execute(&mut self, statement: &str, parameters: Vec<Value>) -> Answer<u64> {
        Self::admit(statement)?;
        self.run(parameters, |client, typed| {
            client.execute_typed(statement, typed)
        })
    }

    fn begin(&mut self) -> Answer<()> {
        let mut state = self.state.borrow_mut();
        state.command("BEGIN")?;
        state.savepoints = 0;
        state.transaction = Transaction::Open;
        self.services.0.borrow_mut().begin();
        Ok(())
    }

    fn commit(&mut self) -> Answer<()> {
        let mut state = self.state.borrow_mut();
        let over = state.calls.platform();
        let failed = state.transaction == Transaction::Failed;
        state.transaction = Transaction::None;
        if failed || over.is_err() {
            state.command("ROLLBACK")?;
            self.services.0.borrow_mut().end(false);
            over?;
            let message = "a statement failed, nothing was saved";
            return Err(Fault::new(FaultKind::Conflict, message));
        }
        let committed = state.command("COMMIT");
        self.services.0.borrow_mut().end(committed.is_ok());
        committed
    }

    fn rollback(&mut self) -> Answer<()> {
        let mut state = self.state.borrow_mut();
        state.transaction = Transaction::None;
        self.services.0.borrow_mut().end(false);
        state.command("ROLLBACK")
    }

    fn savepoint(&mut self) -> Answer<()> {
        let mut state = self.state.borrow_mut();
        if state.savepoints == MAX_SAVEPOINTS {
            let message = "at most 16 savepoints are open at once";
            return Err(Fault::new(FaultKind::Limit, message));
        }
        let next = state.savepoints + 1;
        state.command(&format!("SAVEPOINT attempt_{next}"))?;
        state.savepoints = next;
        self.services.0.borrow_mut().mark();
        Ok(())
    }

    fn release_savepoint(&mut self) -> Answer<()> {
        if self.state.borrow().transaction == Transaction::Failed {
            self.rollback_to_savepoint()?;
            let message = "a statement failed, the attempt was undone";
            return Err(Fault::new(FaultKind::Conflict, message));
        }
        let mut state = self.state.borrow_mut();
        let last = state.savepoints;
        state.command(&format!("RELEASE SAVEPOINT attempt_{last}"))?;
        state.savepoints = last.saturating_sub(1);
        self.services.0.borrow_mut().unmark(true);
        Ok(())
    }

    fn rollback_to_savepoint(&mut self) -> Answer<()> {
        let mut state = self.state.borrow_mut();
        let last = state.savepoints;
        state.command(&format!("ROLLBACK TO SAVEPOINT attempt_{last}"))?;
        state.command(&format!("RELEASE SAVEPOINT attempt_{last}"))?;
        state.savepoints = last.saturating_sub(1);
        state.transaction = Transaction::Open;
        self.services.0.borrow_mut().unmark(false);
        Ok(())
    }

    fn services(&mut self) -> Option<&mut dyn Services> {
        Some(self.acting())
    }

    fn mail(&mut self) -> Option<&mut dyn Mailing> {
        Some(self.acting())
    }

    fn register(&mut self, kind: &str, id: &str) -> Answer<()> {
        self.do_register(kind, id)
    }

    fn unregister(&mut self, kind: &str, id: &str) -> Answer<()> {
        self.do_unregister(kind, id)
    }

    fn transfer(&mut self, kind: &str, id: &str, owner: &str) -> Answer<()> {
        self.do_transfer(kind, id, owner)
    }

    fn check(&mut self, resource: &Resource, action: &str) -> Answer<bool> {
        self.do_check(resource, action)
    }

    fn my_actions(&mut self, resource: &Resource) -> Answer<Vec<String>> {
        self.do_my_actions(resource)
    }

    fn grant(&mut self, resource: &Resource, to: &Grantee, actions: &[&str]) -> Answer<Share> {
        self.do_grant(resource, to, actions)
    }

    fn grants(&mut self, resource: &Resource) -> Answer<Vec<Share>> {
        self.do_grants(resource)
    }

    fn revoke(&mut self, share: i64) -> Answer<()> {
        self.do_revoke(share)
    }

    fn register_shared(
        &mut self,
        kind: &str,
        id: &str,
        members: &[(Grantee, &[&str])],
    ) -> Answer<()> {
        self.do_register_shared(kind, id, members)
    }

    fn accessible(
        &mut self,
        kind: &str,
        action: &str,
        after: Option<&str>,
        limit: u32,
    ) -> Answer<(Vec<Held>, Option<String>)> {
        self.do_accessible(kind, action, after, limit)
    }

    fn allowed(
        &mut self,
        kind: &str,
        id: &str,
        action: &str,
        people: &[String],
    ) -> Answer<Vec<String>> {
        self.do_allowed(kind, id, action, people)
    }

    fn people_on(
        &mut self,
        thing: &Resource,
        action: Option<&str>,
        after: Option<&str>,
        limit: u32,
    ) -> Answer<(Vec<PersonActions>, Option<String>)> {
        self.do_people_on(thing, action, after, limit)
    }

    fn peer(&mut self, name: &str) -> Option<Rc<dyn Any>> {
        self.services.0.borrow().peers.get(name).cloned()
    }

    fn is_installed(&mut self, plugin: &str) -> Answer<bool> {
        let services = self.services.0.borrow();
        let mut names = services.peers.keys();
        Ok(names.any(|name| name.split("::").next() == Some(plugin)))
    }

    fn actor(&mut self) -> Answer<Actor> {
        let actor = self.state.borrow().actor.clone();
        let held = self.services.0.borrow();
        let has_account = !actor.is_service && !actor.is_anonymous;
        Ok(Actor {
            account: has_account.then(|| held.account(&actor.id)),
            time_zone: held.time_zone(&actor.id).filter(|_| has_account),
            ..actor
        })
    }

    fn caller(&mut self) -> Answer<Option<String>> {
        Ok(self.state.borrow().caller.clone())
    }

    fn people(&mut self, ids: &[String]) -> Answer<Vec<Person>> {
        let actor = self.state.borrow().actor.clone();
        let held = self.services.0.borrow();
        if held.background {
            let message = "only a person looks people up";
            return Err(Fault::new(FaultKind::Denied, message));
        }
        asked_people(ids.len())?;
        let found = ids.iter().filter_map(|id| {
            let added = held.people.iter().find(|party| &party.id == id);
            let name = added.map(|party| party.name.clone());
            let name = name.or_else(|| (*id == actor.id).then(|| actor.name.clone()))?;
            Some(Person {
                id: id.clone(),
                name,
            })
        });
        Ok(found.collect())
    }

    fn setting(&mut self, name: &str) -> Answer<Option<SettingValue>> {
        Ok(self.state.borrow().settings.get(name).cloned())
    }

    fn address(&mut self) -> Answer<String> {
        Ok(self.state.borrow().cloud_address.clone())
    }

    fn log(&mut self, level: Level, message: &str, fields: &[(&str, &str)]) {
        let fields: String = fields
            .iter()
            .map(|(key, value)| format!(" {key}={value}"))
            .collect();
        let line = format!("{level:?} {message}{fields}");
        self.state.borrow_mut().log.push(line);
    }
}
