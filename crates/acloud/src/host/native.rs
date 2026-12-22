use std::cell::RefCell;

use super::{Fault, FaultKind, Level, Rows, SettingValue};
use crate::sharing::{Grantee, Resource, Share};
use crate::{Actor, Person, Value};

type Answer<T> = Result<T, Fault>;

fn not_offered<T>() -> Answer<T> {
    Err(Fault::new(
        FaultKind::Unavailable,
        "sharing is not available in local tests yet",
    ))
}

/// Stands in for the server when plugin code runs as an ordinary program.
pub trait Host {
    fn query(&mut self, statement: &str, parameters: Vec<Value>) -> Answer<Rows>;
    fn begin(&mut self) -> Answer<()>;
    fn commit(&mut self) -> Answer<()>;
    fn rollback(&mut self) -> Answer<()>;
    fn actor(&mut self) -> Answer<Actor>;
    fn people(&mut self, ids: &[String]) -> Answer<Vec<Person>>;
    fn setting(&mut self, name: &str) -> Answer<Option<SettingValue>>;
    fn log(&mut self, level: Level, message: &str, fields: &[(&str, &str)]);

    fn register(&mut self, _kind: &str, _id: &str) -> Answer<()> {
        not_offered()
    }
    fn unregister(&mut self, _kind: &str, _id: &str) -> Answer<()> {
        not_offered()
    }
    fn transfer(&mut self, _kind: &str, _id: &str, _owner: &str) -> Answer<()> {
        not_offered()
    }
    fn check(&mut self, _resource: &Resource, _action: &str) -> Answer<bool> {
        not_offered()
    }
    fn grant(&mut self, _resource: &Resource, _to: &Grantee, _actions: &[&str]) -> Answer<Share> {
        not_offered()
    }
    fn grants(&mut self, _resource: &Resource) -> Answer<Vec<Share>> {
        not_offered()
    }
    fn revoke(&mut self, _share: i64) -> Answer<()> {
        not_offered()
    }
}

thread_local! {
    static HOST: RefCell<Option<Box<dyn Host>>> = const { RefCell::new(None) };
}

/// Uses `host` on this thread until the returned guard is dropped.
pub fn install(host: Box<dyn Host>) -> Installed {
    Installed(HOST.with(|slot| slot.borrow_mut().replace(host)))
}

/// Puts the previous host back when dropped.
pub struct Installed(Option<Box<dyn Host>>);

impl Drop for Installed {
    fn drop(&mut self) {
        HOST.with(|slot| *slot.borrow_mut() = self.0.take());
    }
}

fn with<T>(run: impl FnOnce(&mut dyn Host) -> Answer<T>) -> Answer<T> {
    HOST.with(|slot| match slot.try_borrow_mut() {
        Ok(mut slot) => match slot.as_mut() {
            Some(host) => run(host.as_mut()),
            None => Err(Fault::new(
                FaultKind::Unavailable,
                "no local server: use acloud::testing in tests",
            )),
        },
        Err(_) => Err(Fault::new(FaultKind::Unavailable, "called from itself")),
    })
}

pub(crate) fn query(statement: &str, parameters: &[Value]) -> Answer<Rows> {
    with(|host| host.query(statement, parameters.to_vec()))
}

pub(crate) fn begin() -> Answer<()> {
    with(|host| host.begin())
}

pub(crate) fn commit() -> Answer<()> {
    with(|host| host.commit())
}

pub(crate) fn rollback() -> Answer<()> {
    with(|host| host.rollback())
}

pub(crate) fn actor() -> Answer<Actor> {
    with(|host| host.actor())
}

pub(crate) fn people(ids: &[String]) -> Answer<Vec<Person>> {
    with(|host| host.people(ids))
}

pub(crate) fn setting(name: &str) -> Answer<Option<SettingValue>> {
    with(|host| host.setting(name))
}

pub(crate) fn log(level: Level, message: &str, fields: &[(&str, &str)]) {
    let _ = with(|host| {
        host.log(level, message, fields);
        Ok(())
    });
}

pub(crate) fn register(kind: &str, id: &str) -> Answer<()> {
    with(|host| host.register(kind, id))
}

pub(crate) fn unregister(kind: &str, id: &str) -> Answer<()> {
    with(|host| host.unregister(kind, id))
}

pub(crate) fn transfer(kind: &str, id: &str, owner: &str) -> Answer<()> {
    with(|host| host.transfer(kind, id, owner))
}

pub(crate) fn check(resource: &Resource, action: &str) -> Answer<bool> {
    with(|host| host.check(resource, action))
}

pub(crate) fn grant(resource: &Resource, to: &Grantee, actions: &[&str]) -> Answer<Share> {
    with(|host| host.grant(resource, to, actions))
}

pub(crate) fn grants(resource: &Resource) -> Answer<Vec<Share>> {
    with(|host| host.grants(resource))
}

pub(crate) fn revoke(share: i64) -> Answer<()> {
    with(|host| host.revoke(share))
}
