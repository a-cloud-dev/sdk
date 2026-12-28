use super::{Fault, FaultKind, Level, Rows, SettingValue};
use crate::{Actor, Person};

#[allow(unsafe_code)]
pub(crate) mod bindings {
    wit_bindgen::generate!({
        path: ["../../wit/platform", "../../wit/http", "../../wit/service", "wit"],
        world: "acloud:sdk/complete@0.1.0",
        generate_all,
    });
}

pub(crate) mod authorization;
mod fetch;
#[allow(unsafe_code)]
mod handler;
mod mail;
mod part;
mod services;

use bindings::acloud::platform::{config, identity, log as sink, peers, sql, transactions};
use bindings::wasi::clocks::wall_clock;
use bindings::wasi::random::random;

type Answer<T> = Result<T, Fault>;

pub use bindings::acloud::platform::sql::{ColumnType as Kind, Value};

#[inline]
pub(crate) fn query(statement: &str, parameters: &[Value]) -> Answer<Rows> {
    let found = sql::query(statement, parameters)?;
    Ok(Rows { rows: found.rows })
}

pub(crate) fn execute(statement: &str, parameters: &[Value]) -> Answer<u64> {
    Ok(sql::execute(statement, parameters)?)
}

pub(crate) fn begin() -> Answer<()> {
    Ok(transactions::begin()?)
}

pub(crate) fn commit() -> Answer<()> {
    Ok(transactions::commit()?)
}

pub(crate) fn rollback() -> Answer<()> {
    Ok(transactions::rollback()?)
}

pub(crate) fn savepoint() -> Answer<()> {
    Ok(transactions::savepoint()?)
}

pub(crate) fn release_savepoint() -> Answer<()> {
    Ok(transactions::release_savepoint()?)
}

pub(crate) fn rollback_to_savepoint() -> Answer<()> {
    Ok(transactions::rollback_to_savepoint()?)
}

pub(crate) fn actor() -> Answer<Actor> {
    let found = identity::current()?;
    Ok(Actor {
        id: found.id,
        account: found.account,
        name: found.display_name,
        language: found.language,
        time_zone: found.time_zone,
        is_service: found.kind == identity::ActorKind::Service,
        is_anonymous: found.kind == identity::ActorKind::Anonymous,
    })
}

pub(crate) fn caller() -> Answer<Option<String>> {
    Ok(identity::caller()?)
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

pub(crate) fn address() -> Answer<String> {
    Ok(config::address()?)
}

pub(crate) fn is_installed(plugin: &str) -> Answer<bool> {
    Ok(peers::is_installed(plugin)?)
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

#[inline]
pub(crate) fn now_micros() -> i64 {
    let now = wall_clock::now();
    let seconds = i64::try_from(now.seconds).unwrap_or(i64::MAX);
    seconds
        .saturating_mul(1_000_000)
        .saturating_add(i64::from(now.nanoseconds / 1000))
}

#[inline]
pub(crate) fn random_u64() -> u64 {
    random::get_random_u64()
}

pub(crate) use authorization::*;
pub(crate) use fetch::send;
pub(crate) use mail::*;
pub(crate) use part::*;
pub(crate) use services::*;
