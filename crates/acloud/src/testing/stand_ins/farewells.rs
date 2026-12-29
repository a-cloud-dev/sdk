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

#[derive(Default)]
pub(in crate::testing) struct Farewells {
    gone: BTreeMap<String, Gone>,
    away: Vec<String>,
    pub(in crate::testing) told: Option<String>,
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
        let things: Vec<&Key> = things
            .filter(|thing| !self.sharing.is_managed(thing))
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
        let sharing = &self.sharing;
        self.search.retain(|_, entry| {
            let is_named = |one: &Subject| one.kind == kind && one.id == id;
            let stays = |one: &Subject| sharing.exists(&(one.kind.clone(), one.id.clone()));
            !entry.about.iter().any(is_named) || entry.about.iter().any(stays)
        });
        Ok(())
    }
}
