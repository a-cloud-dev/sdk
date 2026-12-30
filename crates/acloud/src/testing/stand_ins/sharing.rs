//! Owners and shares of things, kept in memory.

use std::collections::{BTreeMap, BTreeSet};

use crate::__private::DeclaredResource;
use crate::farewell;
use crate::host::{Fault, FaultKind};
use crate::sharing::{Grantee, Held, PersonActions, Share};

/// The owner of a thing may do everything its kind declares.
fn declared(kind: &str) -> BTreeSet<String> {
    let mut all = inventory::iter::<DeclaredResource>.into_iter();
    let found = all.find(|resource| resource.name == kind);
    let actions = found.map_or(&[][..], |resource| resource.actions);
    actions.iter().map(|&action| action.to_owned()).collect()
}

/// Whether these actions on a thing of the kind show it to who holds them.
fn shows(kind: &str, actions: &BTreeSet<String>) -> bool {
    let mut all = inventory::iter::<DeclaredResource>.into_iter();
    let found = all.find(|resource| resource.name == kind);
    found.is_some_and(|resource| actions.contains(resource.sees))
}

/// The most shares of one thing.
const SHARES: usize = 200;

pub(super) type Thing = (String, String);
type Answer<T> = Result<T, Fault>;

#[derive(Clone, Default)]
pub(crate) struct Sharing {
    owners: BTreeMap<Thing, String>,
    shares: Vec<(Thing, Share)>,
    pub(super) groups: BTreeMap<String, BTreeSet<String>>,
    last: i64,
}

fn thing(kind: &str, id: &str) -> Thing {
    (kind.to_owned(), id.to_owned())
}

fn taken<T>() -> Answer<T> {
    Err(Fault::new(FaultKind::Conflict, "it is already registered"))
}

impl Sharing {
    fn known(&self, thing: &Thing) -> bool {
        self.owners.contains_key(thing) || self.shares.iter().any(|(held, _)| held == thing)
    }

    pub(in crate::testing) fn is_registered(&self, kind: &str, id: &str) -> bool {
        self.known(&thing(kind, id))
    }

    pub(super) fn is_given(&self, group: &str) -> bool {
        let mut shares = self.shares.iter();
        shares.any(|(_, share)| matches!(&share.grantee, Grantee::Group(id) if id == group))
    }

    /// Whether a group with this person in it was given something.
    pub(super) fn is_in_a_given_group(&self, person: &str) -> bool {
        let mut groups = self.groups.iter();
        groups.any(|(group, members)| members.contains(person) && self.is_given(group))
    }

    /// Takes a person who is gone from everything. Returns what they owned, which now
    /// has nobody, and what is shared from the start and they could share.
    pub(super) fn forget_person(&mut self, person: &str) -> Vec<Thing> {
        let is_theirs = |share: &Share| matches!(&share.grantee, Grantee::User(id) if id == person);
        let could_share = |share: &Share| share.actions.iter().any(|action| action == "share");
        let managed = self.shares.iter().filter(|(thing, share)| {
            !self.owners.contains_key(thing) && is_theirs(share) && could_share(share)
        });
        let managed: Vec<Thing> = managed.map(|(thing, _)| thing.clone()).collect();
        self.shares.retain(|(_, share)| !is_theirs(share));
        let mut left = Vec::new();
        for (thing, owner) in &mut self.owners {
            if owner == person {
                owner.clear();
                left.push(thing.clone());
            }
        }
        left.extend(managed);
        left
    }

    pub(super) fn left(&self, thing: &Thing) -> farewell::Thing {
        let shares = self.shares.iter().filter(|(held, _)| held == thing);
        farewell::Thing {
            kind: thing.0.clone(),
            id: thing.1.clone(),
            is_owned: self.owners.contains_key(thing),
            shares: shares.map(|(_, share)| share.clone()).collect(),
        }
    }

    pub(super) fn is_shared_out(&self, thing: &Thing) -> bool {
        self.shares.iter().any(|(held, _)| held == thing)
    }

    /// Whether the person was given `share` by name or through a group.
    pub(super) fn may_share(&self, person: &str, thing: &Thing) -> bool {
        self.shares.iter().any(|(held, share)| {
            held == thing
                && share.grantee != Grantee::Everyone
                && self.holds(person, &share.grantee)
                && share.actions.iter().any(|action| action == "share")
        })
    }

    pub(super) fn is_managed(&self, thing: &Thing) -> bool {
        !self.owners.contains_key(thing) && self.has_manager(thing)
    }

    pub(super) fn give(&mut self, thing: &Thing, to: &str) {
        if let Some(owner) = self.owners.get_mut(thing) {
            to.clone_into(owner);
            return;
        }
        let all = declared(&thing.0);
        let all: Vec<&str> = all.iter().map(String::as_str).collect();
        self.add(thing.clone(), &Grantee::User(to.to_owned()), &all);
    }

    pub(super) fn owner(&self, thing: &Thing) -> Option<String> {
        let owner = self.owners.get(thing).cloned();
        owner.filter(|owner| !owner.is_empty())
    }

    /// Makes the thing nobody's, as what is left to the administrators.
    pub(super) fn keep(&mut self, thing: &Thing) -> Answer<()> {
        if self.owner(thing).is_some() || self.is_shared_out(thing) {
            let message = "others still have it";
            return Err(Fault::new(FaultKind::Conflict, message));
        }
        if declared(&thing.0).is_empty() {
            let message = "the plugin does not declare this resource kind";
            return Err(Fault::new(FaultKind::Invalid, message));
        }
        self.owners.insert(thing.clone(), String::new());
        Ok(())
    }

    pub(super) fn remove(&mut self, thing: &Thing) {
        self.owners.remove(thing);
        self.shares.retain(|(held, _)| held != thing);
    }

    /// Whether the person owns or was given anything at all.
    pub(super) fn has_anything(&self, person: &str) -> bool {
        let is_theirs =
            |grantee: &Grantee| *grantee != Grantee::Everyone && self.holds(person, grantee);
        self.owners.values().any(|owner| owner == person)
            || self
                .shares
                .iter()
                .any(|(_, share)| is_theirs(&share.grantee))
    }

    pub(super) fn holds(&self, person: &str, grantee: &Grantee) -> bool {
        match grantee {
            Grantee::Everyone => true,
            Grantee::User(id) => id == person,
            Grantee::Group(name) => self
                .groups
                .get(name)
                .is_some_and(|members| members.contains(person)),
        }
    }

    /// What the person holds: nothing on what they may not see.
    fn actions(&self, person: &str, thing: &Thing) -> BTreeSet<String> {
        let held = self.given(person, thing);
        match shows(&thing.0, &held) {
            true => held,
            false => BTreeSet::new(),
        }
    }

    fn given(&self, person: &str, thing: &Thing) -> BTreeSet<String> {
        if self.owners.get(thing).is_some_and(|owner| owner == person) {
            return declared(&thing.0);
        }
        let shares = self.shares.iter();
        let mine =
            shares.filter(|(held, share)| held == thing && self.holds(person, &share.grantee));
        mine.flat_map(|(_, share)| share.actions.clone()).collect()
    }

    pub(in crate::testing) fn has_any(&self, person: &str, kind: &str, id: &str) -> bool {
        !self.actions(person, &thing(kind, id)).is_empty()
    }

    /// Everyone of `known`, the owner and whoever a share names, who sees the thing,
    /// with what they may do. In the order of their ids, as on the server.
    pub(in crate::testing) fn people_on(
        &self,
        kind: &str,
        id: &str,
        known: impl Iterator<Item = String>,
    ) -> Vec<PersonActions> {
        let thing = thing(kind, id);
        let shares = self.shares.iter().filter(|(held, _)| *held == thing);
        let named = shares.flat_map(|(_, share)| match &share.grantee {
            Grantee::User(id) => vec![id.clone()],
            Grantee::Group(name) => {
                let members = self.groups.get(name).into_iter().flatten();
                members.cloned().collect()
            }
            Grantee::Everyone => Vec::new(),
        });
        let owner = self.owners.get(&thing).cloned();
        let owner = owner.filter(|owner| !owner.is_empty());
        let everyone: BTreeSet<String> = known.chain(named).chain(owner).collect();
        let mut people: Vec<PersonActions> = everyone
            .into_iter()
            .map(|person| PersonActions {
                actions: self.actions(&person, &thing).into_iter().collect(),
                person,
            })
            .filter(|one| !one.actions.is_empty())
            .collect();
        people.sort_by_key(|one| one.person.parse::<i64>().unwrap_or(i64::MAX));
        people
    }

    pub(crate) fn may(&self, person: &str, kind: &str, id: &str, action: &str) -> bool {
        self.actions(person, &thing(kind, id)).contains(action)
    }

    fn need(&self, person: &str, thing: &Thing, action: &str) -> Answer<()> {
        if self.actions(person, thing).contains(action) {
            Ok(())
        } else {
            Err(Fault::new(FaultKind::Denied, ""))
        }
    }

    /// Sharing needs `share`; a kind without it is managed by its owner.
    fn need_manage(&self, person: &str, thing: &Thing) -> Answer<()> {
        if declared(&thing.0).contains("share") {
            return self.need(person, thing, "share");
        }
        let owns = self.owners.get(thing).is_some_and(|owner| owner == person);
        match owns && !self.actions(person, thing).is_empty() {
            true => Ok(()),
            false => Err(Fault::new(FaultKind::Denied, "")),
        }
    }

    pub(crate) fn register(&mut self, person: &str, kind: &str, id: &str) -> Answer<()> {
        let thing = thing(kind, id);
        if self.known(&thing) {
            return taken();
        }
        self.owners.insert(thing, person.to_owned());
        Ok(())
    }

    /// What is shared and belongs to nobody alone keeps someone who may share it.
    fn has_manager(&self, thing: &Thing) -> bool {
        let shares = self.shares.iter().filter(|(held, _)| held == thing);
        shares
            .filter(|(_, share)| share.actions.iter().any(|action| action == "share"))
            .any(|(_, share)| match &share.grantee {
                Grantee::Group(name) => self.groups.get(name).is_some_and(|of| !of.is_empty()),
                Grantee::Everyone | Grantee::User(_) => true,
            })
    }

    /// Nobody gives or takes what they may not do themselves.
    fn may_change(&self, person: &str, thing: &Thing, to: &Grantee, wanted: &[&str]) -> Answer<()> {
        let shares = self.shares.iter();
        let current: Vec<&str> = shares
            .filter(|(held, share)| held == thing && &share.grantee == to)
            .flat_map(|(_, share)| share.actions.iter().map(String::as_str))
            .collect();
        let is_own = matches!(to, Grantee::User(id) if id == person);
        if is_own && !current.is_empty() && wanted.iter().all(|a| current.contains(a)) {
            return Ok(());
        }
        self.need_manage(person, thing)?;
        let mut all = wanted.iter().chain(&current);
        all.try_for_each(|action| self.need(person, thing, action))
    }

    fn keeping_a_manager<T>(
        &mut self,
        thing: &Thing,
        change: impl FnOnce(&mut Self) -> T,
    ) -> Answer<T> {
        let before = self.shares.clone();
        let done = change(self);
        if self.owners.contains_key(thing) || self.has_manager(thing) {
            return Ok(done);
        }
        self.shares = before;
        let message = "a shared resource keeps at least one person who may share it";
        Err(Fault::new(FaultKind::Conflict, message))
    }

    pub(crate) fn register_shared(
        &mut self,
        kind: &str,
        id: &str,
        members: &[(Grantee, &[&str])],
    ) -> Answer<()> {
        let thing = thing(kind, id);
        if self.known(&thing) {
            return taken();
        }
        if members.len() > SHARES {
            return Err(Fault::new(FaultKind::Limit, "too many shares"));
        }
        self.keeping_a_manager(&thing, |held| {
            for (grantee, actions) in members {
                held.add(thing.clone(), grantee, actions);
            }
        })
    }

    fn add(&mut self, thing: Thing, grantee: &Grantee, actions: &[&str]) -> Share {
        self.last += 1;
        let share = Share {
            id: self.last,
            grantee: grantee.clone(),
            actions: actions.iter().map(|a| (*a).to_owned()).collect(),
        };
        self.shares
            .retain(|(held, s)| held != &thing || &s.grantee != grantee);
        self.shares.push((thing, share.clone()));
        share
    }

    pub(crate) fn grant(
        &mut self,
        person: &str,
        (kind, id): (&str, &str),
        to: &Grantee,
        actions: &[&str],
    ) -> Answer<Share> {
        let thing = thing(kind, id);
        self.may_change(person, &thing, to, actions)?;
        let of_it = self.shares.iter().filter(|(held, _)| held == &thing);
        let others = of_it.filter(|(_, share)| &share.grantee != to).count();
        if others >= SHARES {
            return Err(Fault::new(FaultKind::Limit, "too many shares"));
        }
        self.keeping_a_manager(&thing.clone(), |held| held.add(thing, to, actions))
    }

    pub(crate) fn grants(&self, person: &str, kind: &str, id: &str) -> Answer<Vec<Share>> {
        let thing = thing(kind, id);
        self.need_manage(person, &thing)?;
        let shares = self.shares.iter().filter(|(held, _)| held == &thing);
        Ok(shares.map(|(_, share)| share.clone()).collect())
    }

    pub(crate) fn revoke(&mut self, person: &str, share: i64) -> Answer<()> {
        let found = self.shares.iter().find(|(_, held)| held.id == share);
        let Some((thing, of_it)) = found else {
            return Err(Fault::new(FaultKind::Denied, ""));
        };
        self.may_change(person, thing, &of_it.grantee, &[])?;
        let thing = thing.clone();
        self.keeping_a_manager(&thing, |held| {
            held.shares.retain(|(_, one)| one.id != share)
        })
    }

    pub(crate) fn transfer(&mut self, person: &str, kind: &str, id: &str, to: &str) -> Answer<()> {
        let thing = thing(kind, id);
        if self.owners.get(&thing).is_none_or(|owner| owner != person) {
            return Err(Fault::new(FaultKind::Denied, ""));
        }
        self.need_manage(person, &thing)?;
        self.owners.insert(thing, to.to_owned());
        Ok(())
    }

    pub(crate) fn unregister(&mut self, person: &str, kind: &str, id: &str) -> Answer<()> {
        let thing = thing(kind, id);
        let owner = self.owners.get(&thing);
        if owner.is_some_and(|owner| owner != person) {
            return Err(Fault::new(FaultKind::Denied, ""));
        }
        self.need_manage(person, &thing)?;
        let shared = self.shares.iter().filter(|(held, _)| held == &thing);
        for action in shared.flat_map(|(_, share)| &share.actions) {
            self.need(person, &thing, action)?;
        }
        self.remove(&thing);
        Ok(())
    }

    pub(crate) fn accessible(
        &self,
        person: &str,
        kind: &str,
        action: &str,
        after: Option<&str>,
        limit: u32,
    ) -> (Vec<Held>, Option<String>) {
        let things = self.owners.keys().chain(self.shares.iter().map(|(t, _)| t));
        let ids: BTreeSet<&String> = things.filter(|t| t.0 == kind).map(|t| &t.1).collect();
        let mut found: Vec<Held> = ids
            .into_iter()
            .filter(|id| after.is_none_or(|after| id.as_str() > after))
            .filter_map(|id| {
                let actions = self.actions(person, &thing(kind, id));
                actions.contains(action).then(|| Held {
                    id: id.clone(),
                    actions: actions.into_iter().collect(),
                })
            })
            .collect();
        let more = found.len() > limit as usize;
        found.truncate(limit as usize);
        let next = found.last().filter(|_| more).map(|held| held.id.clone());
        (found, next)
    }
}
