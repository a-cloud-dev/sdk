//! A database of its own for one measurement, removed afterwards.

use std::error::Error;
use std::time::{SystemTime, UNIX_EPOCH};

use acloud_conformance::{Database, Value};
use postgres::types::{ToSql, Type};
use postgres::{Client, Config, NoTls};

const NOTES: &str = "CREATE TABLE note (id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY, \
                     title text NOT NULL, done boolean NOT NULL); \
                     INSERT INTO note (title, done) \
                     SELECT 'note number ' || n, n % 2 = 0 FROM generate_series(1, 200) AS n; \
                     ANALYZE note;";

type Failed = Box<dyn Error>;

pub struct Scratch {
    admin: Config,
    name: String,
}

impl Scratch {
    pub fn with_notes() -> Result<Self, Failed> {
        let admin: Config = std::env::var("DATABASE_URL")?.parse()?;
        let millis = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
        let name = format!("acloud_wall_{}_{millis}", std::process::id());
        admin
            .connect(NoTls)?
            .batch_execute(&format!("CREATE DATABASE \"{name}\""))?;
        let scratch = Self { admin, name };
        scratch.client()?.batch_execute(NOTES)?;
        Ok(scratch)
    }

    fn client(&self) -> Result<Client, postgres::Error> {
        self.admin.clone().dbname(&self.name).connect(NoTls)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let drop = format!("DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)", self.name);
        let dropped = self
            .admin
            .connect(NoTls)
            .and_then(|mut admin| admin.batch_execute(&drop));
        if let Err(error) = dropped {
            eprintln!("could not remove the database {}: {error}", self.name);
        }
    }
}

struct Connection(Client);

fn parameter(value: &Value) -> Result<(&(dyn ToSql + Sync), Type), String> {
    match value {
        Value::Boolean(found) => Ok((found, Type::BOOL)),
        Value::Int64(found) => Ok((found, Type::INT8)),
        Value::Text(found) => Ok((found, Type::TEXT)),
        other => Err(format!("the measurement does not send {other:?}")),
    }
}

fn cell(row: &postgres::Row, at: usize) -> Result<Value, postgres::Error> {
    let kind = row.columns().get(at).map(|column| column.type_().clone());
    Ok(match kind {
        Some(Type::BOOL) => Value::Boolean(row.try_get(at)?),
        Some(Type::INT8) => Value::Int64(row.try_get(at)?),
        _ => Value::Text(row.try_get(at)?),
    })
}

impl Database for Connection {
    fn query(&mut self, statement: &str, parameters: &[Value]) -> Result<Vec<Vec<Value>>, String> {
        let typed = parameters
            .iter()
            .map(parameter)
            .collect::<Result<Vec<_>, _>>()?;
        let found = self
            .0
            .query_typed(statement, &typed)
            .map_err(|error| error.to_string())?;
        found
            .iter()
            .map(|row| (0..row.len()).map(|at| cell(row, at)).collect())
            .collect::<Result<_, _>>()
            .map_err(|error: postgres::Error| error.to_string())
    }

    fn command(&mut self, command: &str) -> Result<(), String> {
        self.0
            .batch_execute(command)
            .map_err(|error| error.to_string())
    }
}

pub fn connect(scratch: &Scratch) -> Result<Box<dyn Database>, Failed> {
    Ok(Box::new(Connection(scratch.client()?)))
}
