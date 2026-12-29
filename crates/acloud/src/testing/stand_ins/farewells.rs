//! People who are gone, and what the event about it may still do.

use std::collections::BTreeMap;

use super::StandIns;
use super::sharing::Thing as Key;
use crate::Subject;
use crate::farewell::{GivenTo, Thing};
use crate::host::{Answer, Fault, FaultKind};
use crate::identity::Standing;

struct Gone {
    given_to: GivenTo,
    things: Vec<Key>,
}

/// What a plugin left to the administrators, as they see it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftThing {
    pub kind: String,
    pub id: String,
    pub name: String,
    pub size: Option<u64>,
    is_decided: bool,
}

impl LeftThing {
    fn is(&self, key: &Key) -> bool {
        self.kind == key.0 && self.id == key.1
    }
}

#[derive(Default)]
pub(in crate::testing) struct Farewells {
    gone: BTreeMap<String, Gone>,
    away: Vec<String>,
    left: Vec<LeftThing>,
    pub(in crate::testing) told: Option<String>,
    pub(in crate::testing) decided: Option<Key>,
}

fn denied<T>() -> Answer<T> {
    let message = "only while `platform::PERSON_REMOVED` about somebody who is gone is handled";
    Err(Fault::new(FaultKind::Denied, message))
}

impl StandIns {
    /// Someone is gone for good. Deliver `platform::PERSON_REMOVED` for the plugin to
    /// hear of it.
    pub fn remove_person(&mut self, person: &str, given_to: GivenTo) {
        self.people.retain(|party| party.id != person);
        let things = self.sharing.forget_person(person);
        let gone = Gone { given_to, things };
        self.farewells.gone.insert(person.to_owned(), gone);
    }

    /// Someone is disabled or deleted and can still come back.
    pub fn send_away(&mut self, person: &str) {
        self.farewells.away.push(person.to_owned());
    }

    pub(super) fn standing_of(&self, person: &str) -> Standing {
        if self.farewells.gone.contains_key(person) {
            Standing::Gone
        } else if !self.sharing.has_anything(person) {
            Standing::Unknown
        } else if self.farewells.away.iter().any(|away| away == person) {
            Standing::Away
        } else if self.is_known(person) {
            Standing::Active
        } else {
            Standing::Unknown
        }
    }

    fn told_of(&self) -> Answer<&Gone> {
        let told = self.farewells.told.as_ref();
        told.and_then(|person| self.farewells.gone.get(person))
            .map_or_else(denied, Ok)
    }

    pub(super) fn given_to(&self) -> Answer<GivenTo> {
        Ok(self.told_of()?.given_to.clone())
    }

    pub(super) fn things_left(
        &self,
        after: Option<&str>,
        limit: u32,
    ) -> Answer<(Vec<Thing>, Option<String>)> {
        let from = after.and_then(|at| at.parse().ok()).unwrap_or(0);
        let things = self.told_of()?.things.iter();
        let is_left = |thing: &Key| self.farewells.left.iter().any(|one| one.is(thing));
        let things: Vec<&Key> = things
            .filter(|thing| !self.sharing.is_managed(thing) && !is_left(thing))
            .collect();
        let page: Vec<Thing> = things
            .iter()
            .skip(from)
            .take(limit as usize)
            .map(|key| self.sharing.left(key))
            .collect();
        let next = from + page.len();
        Ok((page, (next < things.len()).then(|| next.to_string())))
    }

    fn settle(&mut self, key: &Key) -> Answer<()> {
        if !self.told_of()?.things.contains(key) {
            return Err(Fault::new(FaultKind::NotFound, ""));
        }
        if self.sharing.is_managed(key) {
            let message = "somebody else manages it";
            return Err(Fault::new(FaultKind::Conflict, message));
        }
        for gone in self.farewells.gone.values_mut() {
            gone.things.retain(|thing| thing != key);
        }
        Ok(())
    }

    pub(super) fn hand_over(&mut self, kind: &str, id: &str, to: &str) -> Answer<()> {
        let key = (kind.to_owned(), id.to_owned());
        let is_chosen = self.told_of()?.given_to == GivenTo::Person(to.to_owned());
        let may_get = is_chosen || self.sharing.may_share(to, &key);
        let is_away = self.farewells.away.iter().any(|away| away == to);
        if !may_get || is_away || !self.is_known(to) {
            return denied();
        }
        self.settle(&key)?;
        self.sharing.give(&key, to);
        Ok(())
    }

    pub(super) fn let_go(&mut self, kind: &str, id: &str) -> Answer<()> {
        let key = (kind.to_owned(), id.to_owned());
        if self.told_of()?.things.contains(&key) && self.sharing.is_shared_out(&key) {
            let message = "others still have it";
            return Err(Fault::new(FaultKind::Conflict, message));
        }
        self.settle(&key)?;
        self.sharing.remove(&key);
        self.forget_entries(&key);
        Ok(())
    }

    fn forget_entries(&mut self, (kind, id): &Key) {
        let is_named = |one: &Subject| one.kind == *kind && one.id == *id;
        self.search
            .retain(|_, entry| !entry.about.iter().any(is_named));
    }

    /// What the plugin left to the administrators and still waits for them.
    pub fn left(&self) -> Vec<LeftThing> {
        let waiting = self.farewells.left.iter();
        waiting.filter(|one| !one.is_decided).cloned().collect()
    }

    pub(in crate::testing) fn decide(&mut self, key: &Key, to: Option<&str>) -> Result<(), String> {
        if to.is_some_and(|to| !self.is_known(to)) {
            return Err("add the person who gets it first".to_owned());
        }
        let mut left = self.farewells.left.iter_mut();
        let Some(found) = left.find(|one| one.is(key) && !one.is_decided) else {
            return Err("the plugin left no such thing".to_owned());
        };
        found.is_decided = true;
        if let Some(to) = to {
            self.sharing.give(key, to);
        }
        for gone in self.farewells.gone.values_mut() {
            gone.things.retain(|thing| thing != key);
        }
        Ok(())
    }

    pub(super) fn leave(
        &mut self,
        (kind, id): (&str, &str),
        name: &str,
        size: Option<u64>,
    ) -> Answer<()> {
        let key = (kind.to_owned(), id.to_owned());
        if !self.told_of()?.things.contains(&key) {
            return Err(Fault::new(FaultKind::NotFound, ""));
        }
        self.keep(&key, name, size)
    }

    pub(super) fn leave_later(
        &mut self,
        (kind, id): (&str, &str),
        name: &str,
        size: Option<u64>,
    ) -> Answer<()> {
        if !self.background {
            let message = "only a job or an event leaves something to the administrators";
            return Err(Fault::new(FaultKind::Denied, message));
        }
        self.keep(&(kind.to_owned(), id.to_owned()), name, size)
    }

    fn keep(&mut self, key: &Key, name: &str, size: Option<u64>) -> Answer<()> {
        let mut left = self.farewells.left.iter();
        if left.any(|one| one.is(key) && one.is_decided && self.sharing.owner(key).is_none()) {
            let message = "an administrator has already decided";
            return Err(Fault::new(FaultKind::Conflict, message));
        }
        self.sharing.keep(key)?;
        self.farewells.left.retain(|one| !one.is(key));
        self.farewells.left.push(LeftThing {
            kind: key.0.clone(),
            id: key.1.clone(),
            name: name.split_whitespace().collect::<Vec<_>>().join(" "),
            size,
            is_decided: false,
        });
        self.forget_entries(key);
        Ok(())
    }

    fn decided(&self) -> Answer<&Key> {
        self.farewells.decided.as_ref().ok_or_else(|| {
            let message = "only while the decision of an administrator is handled";
            Fault::new(FaultKind::Denied, message)
        })
    }

    pub(super) fn new_owner(&self) -> Answer<Option<String>> {
        Ok(self.sharing.owner(self.decided()?))
    }

    pub(super) fn settled(&mut self) -> Answer<()> {
        let key = self.decided()?.clone();
        if self.sharing.owner(&key).is_none() {
            self.sharing.remove(&key);
            self.forget_entries(&key);
        }
        self.farewells.left.retain(|one| !one.is(&key));
        Ok(())
    }
}
