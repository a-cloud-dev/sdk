use super::{Fault, FaultKind, Level, Rows, SettingValue};
use crate::{Actor, Person};

#[allow(unsafe_code)]
pub(crate) mod bindings {
    wit_bindgen::generate!({
        path: ["../../wit/platform", "../../wit/http", "wit"],
        world: "acloud:sdk/plugin@0.1.0",
        generate_all,
    });
}

pub(crate) mod authorization;
#[allow(unsafe_code)]
mod handler;

use bindings::acloud::platform::{config, identity, log as sink, sql};

type Answer<T> = Result<T, Fault>;

macro_rules! faults {
    ($($module:path),*) => {$(
        impl From<$module> for Fault {
            fn from(error: $module) -> Self {
                type E = $module;
                let (kind, message) = match error {
                    E::Denied => (FaultKind::Denied, String::new()),
                    E::Invalid(message) => (FaultKind::Invalid, message),
                    E::Conflict(message) => (FaultKind::Conflict, message),
                    E::Limit(message) => (FaultKind::Limit, message),
                    E::Unavailable => (FaultKind::Unavailable, String::new()),
                };
                Self { kind, message }
            }
        }
    )*};
}

faults!(sql::Error, identity::Error, config::Error);
pub(crate) use faults;

pub use bindings::acloud::platform::sql::{ColumnType as Kind, Value};

#[inline]
pub(crate) fn query(statement: &str, parameters: &[Value]) -> Answer<Rows> {
    let found = sql::query(statement, parameters)?;
    Ok(Rows { rows: found.rows })
}

pub(crate) fn begin() -> Answer<()> {
    Ok(sql::begin()?)
}

pub(crate) fn commit() -> Answer<()> {
    Ok(sql::commit()?)
}

pub(crate) fn rollback() -> Answer<()> {
    Ok(sql::rollback()?)
}

pub(crate) fn actor() -> Answer<Actor> {
    let found = identity::current()?;
    Ok(Actor {
        id: found.id,
        name: found.display_name,
        language: found.language,
        time_zone: found.time_zone,
        is_service: found.kind == identity::ActorKind::Service,
    })
}

pub(crate) fn people(ids: &[String]) -> Answer<Vec<Person>> {
    let found = identity::lookup(ids)?;
    Ok(found
        .into_iter()
        .map(|person| Person {
            id: person.id,
            name: person.display_name,
        })
        .collect())
}

pub(crate) fn setting(name: &str) -> Answer<Option<SettingValue>> {
    Ok(config::get(name)?.map(|value| match value {
        config::Value::Text(text) => SettingValue::Text(text),
        config::Value::Integer(number) => SettingValue::Integer(number),
        config::Value::Boolean(flag) => SettingValue::Boolean(flag),
    }))
}

pub(crate) fn log(level: Level, message: &str, fields: &[(&str, &str)]) {
    let level = match level {
        Level::Debug => sink::Level::Debug,
        Level::Info => sink::Level::Info,
        Level::Warn => sink::Level::Warn,
        Level::Error => sink::Level::Error,
    };
    let fields: Vec<(String, String)> = fields
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    let _ = sink::write(level, message, &fields);
}

pub(crate) use authorization::*;
