use std::any::Any;
use std::cell::{Cell, RefCell};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use super::measure;
use super::{Connections, Fault, FaultKind, Level, Mailing, Rows, Services, SettingValue};
use crate::sharing::{Grantee, Held, PersonActions, Resource, Share};
use crate::{Actor, Person, Value};

pub type Answer<T> = Result<T, Fault>;

pub(crate) fn not_offered<T>() -> Answer<T> {
    Err(Fault::new(
        FaultKind::Unavailable,
        "this is not available in local tests yet",
    ))
}

/// Stands in for the server when plugin code runs as an ordinary program.
pub trait Host {
    fn query(&mut self, statement: &str, parameters: Vec<Value>) -> Answer<Rows>;
    /// Runs a change and says how many rows it touched.
    fn execute(&mut self, _statement: &str, _parameters: Vec<Value>) -> Answer<u64> {
        not_offered()
    }
    fn begin(&mut self) -> Answer<()>;
    fn commit(&mut self) -> Answer<()>;
    fn rollback(&mut self) -> Answer<()>;
    fn savepoint(&mut self) -> Answer<()> {
        not_offered()
    }
    fn release_savepoint(&mut self) -> Answer<()> {
        not_offered()
    }
    fn rollback_to_savepoint(&mut self) -> Answer<()> {
        not_offered()
    }
    fn actor(&mut self) -> Answer<Actor>;
    /// The plugin that calls, if a plugin does.
    fn caller(&mut self) -> Answer<Option<String>> {
        Ok(None)
    }
    fn people(&mut self, ids: &[String]) -> Answer<Vec<Person>>;
    fn setting(&mut self, name: &str) -> Answer<Option<SettingValue>>;
    fn address(&mut self) -> Answer<String> {
        not_offered()
    }
    fn log(&mut self, level: Level, message: &str, fields: &[(&str, &str)]);

    fn services(&mut self) -> Option<&mut dyn Services> {
        None
    }

    fn mail(&mut self) -> Option<&mut dyn Mailing> {
        None
    }

    fn connections(&mut self) -> Option<&mut dyn Connections> {
        None
    }

    /// Called before each call to the platform, to hold the limit of the server.
    fn platform_call(&mut self) -> Answer<()> {
        Ok(())
    }

    /// Called before each call to another plugin.
    fn plugin_call(&mut self) -> Answer<()> {
        Ok(())
    }

    /// The function a test put in place of one of another plugin.
    fn peer(&mut self, _name: &str) -> Option<Rc<dyn Any>> {
        None
    }

    /// Whether a test put anything in place of a function of this plugin.
    fn is_installed(&mut self, _plugin: &str) -> Answer<bool> {
        Ok(false)
    }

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
    fn my_actions(&mut self, _resource: &Resource) -> Answer<Vec<String>> {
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
    fn register_shared(
        &mut self,
        _kind: &str,
        _id: &str,
        _members: &[(Grantee, &[&str])],
    ) -> Answer<()> {
        not_offered()
    }
    fn accessible(
        &mut self,
        _kind: &str,
        _action: &str,
        _after: Option<&str>,
        _limit: u32,
    ) -> Answer<(Vec<Held>, Option<String>)> {
        not_offered()
    }
    fn allowed(
        &mut self,
        _kind: &str,
        _id: &str,
        _action: &str,
        _people: &[String],
    ) -> Answer<Vec<String>> {
        not_offered()
    }
    fn people_on(
        &mut self,
        _thing: &Resource,
        _action: Option<&str>,
        _after: Option<&str>,
        _limit: u32,
    ) -> Answer<(Vec<PersonActions>, Option<String>)> {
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

thread_local! {
    static READING_TOOL: Cell<bool> = const { Cell::new(false) };
}

/// Until dropped, the platform answers as it does for a tool that only reads.
pub(crate) fn reading_tool(read_only: bool) -> ReadingTool {
    ReadingTool(READING_TOOL.replace(read_only || READING_TOOL.get()))
}

pub(crate) struct ReadingTool(bool);

impl Drop for ReadingTool {
    fn drop(&mut self) {
        READING_TOOL.set(self.0);
    }
}

pub(super) fn refuse_reading() -> Answer<()> {
    if READING_TOOL.get() {
        return Err(Fault::new(FaultKind::Denied, ""));
    }
    Ok(())
}

/// One call to the platform that changes something.
pub(super) fn change<T: Serialize>(
    arguments: impl Serialize,
    run: impl FnOnce(&mut dyn Host) -> Answer<T>,
) -> Answer<T> {
    refuse_reading()?;
    with(arguments, run)
}

/// Reaches the host without counting a call.
pub(super) fn reach<T>(run: impl FnOnce(&mut dyn Host) -> Answer<T>) -> Answer<T> {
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

fn fits(size: usize, what: &str) -> Answer<()> {
    if size > measure::MOST {
        let message = format!("{what} exceed the value limit: 1 MiB in one call is the most");
        return Err(Fault::new(FaultKind::Limit, message));
    }
    Ok(())
}

/// One call to the platform. `arguments` is a tuple of what crosses with it.
pub(super) fn with<T: Serialize>(
    arguments: impl Serialize,
    run: impl FnOnce(&mut dyn Host) -> Answer<T>,
) -> Answer<T> {
    reach(|host| {
        host.platform_call()?;
        fits(measure::of(&arguments).saturating_sub(8), "arguments")?;
        let answer = run(host)?;
        fits(measure::of(&answer).saturating_add(8), "result")?;
        Ok(answer)
    })
}

pub(crate) fn peer(name: &str) -> Option<Rc<dyn Any>> {
    reach(|host| Ok(host.peer(name))).ok().flatten()
}

pub(crate) fn count_plugin_call() -> Answer<()> {
    reach(|host| host.plugin_call())
}

pub(crate) fn query(statement: &str, parameters: &[Value]) -> Answer<Rows> {
    with((statement, parameters), |host| {
        host.query(statement, parameters.to_vec())
    })
}

pub(crate) fn execute(statement: &str, parameters: &[Value]) -> Answer<u64> {
    with((statement, parameters), |host| {
        host.execute(statement, parameters.to_vec())
    })
}

pub(crate) fn begin() -> Answer<()> {
    with((), |host| host.begin())
}

pub(crate) fn commit() -> Answer<()> {
    reach(|host| host.commit())
}

pub(crate) fn rollback() -> Answer<()> {
    reach(|host| host.rollback())
}

pub(crate) fn savepoint() -> Answer<()> {
    with((), |host| host.savepoint())
}

pub(crate) fn release_savepoint() -> Answer<()> {
    reach(|host| host.release_savepoint())
}

pub(crate) fn rollback_to_savepoint() -> Answer<()> {
    reach(|host| host.rollback_to_savepoint())
}

pub(crate) fn actor() -> Answer<Actor> {
    with((), |host| host.actor())
}

pub(crate) fn caller() -> Answer<Option<String>> {
    with((), |host| host.caller())
}

pub(crate) fn people(ids: &[String]) -> Answer<Vec<Person>> {
    with((ids,), |host| host.people(ids))
}

pub(crate) fn setting(name: &str) -> Answer<Option<SettingValue>> {
    with((name,), |host| host.setting(name))
}

pub(crate) fn address() -> Answer<String> {
    with((), |host| host.address())
}

pub(crate) fn is_installed(plugin: &str) -> Answer<bool> {
    with((plugin,), |host| host.is_installed(plugin))
}

pub(crate) fn log(level: Level, message: &str, fields: &[(&str, &str)]) {
    let _ = with((message, fields), |host| {
        host.log(level, message, fields);
        Ok(())
    });
}

pub(crate) fn register(kind: &str, id: &str) -> Answer<()> {
    change((kind, id), |host| host.register(kind, id))
}

pub(crate) fn unregister(kind: &str, id: &str) -> Answer<()> {
    change((kind, id), |host| host.unregister(kind, id))
}

pub(crate) fn transfer(kind: &str, id: &str, owner: &str) -> Answer<()> {
    change((kind, id, owner), |host| host.transfer(kind, id, owner))
}

pub(crate) fn check(resource: &Resource, action: &str) -> Answer<bool> {
    with((resource, action), |host| host.check(resource, action))
}

pub(crate) fn my_actions(resource: &Resource) -> Answer<Vec<String>> {
    with((resource,), |host| host.my_actions(resource))
}

pub(crate) fn grant(resource: &Resource, to: &Grantee, actions: &[&str]) -> Answer<Share> {
    change((resource, to, actions), |host| {
        host.grant(resource, to, actions)
    })
}

pub(crate) fn grants(resource: &Resource) -> Answer<Vec<Share>> {
    with((resource,), |host| host.grants(resource))
}

pub(crate) fn revoke(share: i64) -> Answer<()> {
    change((share,), |host| host.revoke(share))
}

pub(crate) fn register_shared(kind: &str, id: &str, members: &[(Grantee, &[&str])]) -> Answer<()> {
    change((kind, id, members), |host| {
        host.register_shared(kind, id, members)
    })
}

pub(crate) fn accessible(
    kind: &str,
    action: &str,
    after: Option<&str>,
    limit: u32,
) -> Answer<(Vec<Held>, Option<String>)> {
    with((kind, action, after, limit), |host| {
        host.accessible(kind, action, after, limit)
    })
}

pub(crate) fn allowed(
    kind: &str,
    id: &str,
    action: &str,
    people: &[String],
) -> Answer<Vec<String>> {
    with((kind, id, action, people), |host| {
        host.allowed(kind, id, action, people)
    })
}

pub(crate) fn people_on(
    thing: &Resource,
    action: Option<&str>,
    after: Option<&str>,
    limit: u32,
) -> Answer<(Vec<PersonActions>, Option<String>)> {
    with((thing, action, after, limit), |host| {
        host.people_on(thing, action, after, limit)
    })
}

pub(crate) fn now_micros() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| {
        i64::try_from(since.as_micros()).unwrap_or(i64::MAX)
    })
}

/// Good enough for tests; the server has a real source of randomness.
pub(crate) fn random_u64() -> u64 {
    RandomState::new().build_hasher().finish()
}
