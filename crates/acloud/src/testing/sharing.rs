//! The part of the local server that answers about sharing.

use super::host::PostgresHost;
use super::stand_ins::{Sharing, StandIns, asked_people, limits};
use crate::__private::DeclaredResource;
use crate::directory::PartyKind;
use crate::host::{Fault, FaultKind};
use crate::sharing::{Grantee, Held, PersonActions, Resource, Share};

type Answer<T> = std::result::Result<T, Fault>;

const MAX_ACTIONS: usize = 16;

/// The server takes no other names of kinds and no other ids.
fn reference(kind: &str, id: &str) -> Answer<()> {
    limits::name(kind)?;
    if id.contains('\0') {
        return Err(Fault::new(FaultKind::Invalid, "an id has no null byte"));
    }
    limits::id(id)
}

/// A share names at least one action and at most sixteen, and among them the
/// one that means seeing.
fn shareable(kind: &str, actions: &[&str]) -> Answer<()> {
    if !(1..=MAX_ACTIONS).contains(&actions.len()) {
        let message = "1 to 16 actions that the plugin declares for this kind";
        return Err(Fault::new(FaultKind::Invalid, message));
    }
    declared(kind, actions)?;
    gives_something(kind, actions)
}

fn gives_something(kind: &str, actions: &[&str]) -> Answer<()> {
    let mut all = inventory::iter::<DeclaredResource>.into_iter();
    let Some(found) = all.find(|resource| resource.name == kind) else {
        return Ok(());
    };
    let sees = found.sees;
    if actions.contains(&sees) {
        return Ok(());
    }
    let named = actions.join("`, `");
    let message =
        format!("`{named}` without `{sees}` on kind `{kind}` gives nothing: share `{sees}` too");
    Err(Fault::new(FaultKind::Invalid, message))
}

/// The server knows no kind and no action that the plugin does not declare.
fn declared(kind: &str, actions: &[&str]) -> Answer<()> {
    let mut all = inventory::iter::<DeclaredResource>.into_iter();
    let Some(found) = all.find(|resource| resource.name == kind) else {
        let message = format!("declare the kind {kind} with #[acloud::resource]");
        return Err(Fault::new(FaultKind::Invalid, message));
    };
    let unknown = actions
        .iter()
        .find(|action| !found.actions.contains(action));
    unknown.map_or(Ok(()), |action| {
        let message = format!("{kind} has no action {action} in its #[acloud::resource]");
        Err(Fault::new(FaultKind::Invalid, message))
    })
}

/// Everyone the test has named as a person, and the one asking.
fn users(stand_ins: &StandIns, caller: String) -> impl Iterator<Item = String> {
    let parties = stand_ins.people.iter();
    let users = parties.filter(|one| one.kind == PartyKind::User);
    users.map(|one| one.id.clone()).chain([caller])
}

impl PostgresHost {
    /// The person asking, and the shares. A job and an event handler have no
    /// person, and the server refuses them.
    fn shares<T>(&mut self, run: impl FnOnce(&str, &mut Sharing) -> Answer<T>) -> Answer<T> {
        let person = self.state.borrow().actor.id.clone();
        let mut stand_ins = self.services.0.borrow_mut();
        if stand_ins.background {
            let message = "only a person can ask or change who may do what";
            return Err(Fault::new(FaultKind::Denied, message));
        }
        run(&person, &mut stand_ins.sharing)
    }

    pub(super) fn do_register(&mut self, kind: &str, id: &str) -> Answer<()> {
        reference(kind, id)?;
        declared(kind, &[])?;
        self.shares(|me, held| held.register(me, kind, id))
    }

    pub(super) fn do_unregister(&mut self, kind: &str, id: &str) -> Answer<()> {
        reference(kind, id)?;
        self.shares(|me, held| held.unregister(me, kind, id))?;
        self.services.0.borrow_mut().forget_room(kind, id);
        Ok(())
    }

    pub(super) fn do_transfer(&mut self, kind: &str, id: &str, to: &str) -> Answer<()> {
        reference(kind, id)?;
        self.shares(|me, held| held.transfer(me, kind, id, to))
    }

    pub(super) fn do_check(&mut self, thing: &Resource, action: &str) -> Answer<bool> {
        reference(thing.kind(), thing.id())?;
        self.shares(|me, held| Ok(held.may(me, thing.kind(), thing.id(), action)))
    }

    pub(super) fn do_grant(
        &mut self,
        thing: &Resource,
        to: &Grantee,
        actions: &[&str],
    ) -> Answer<Share> {
        reference(thing.kind(), thing.id())?;
        shareable(thing.kind(), actions)?;
        let thing = (thing.kind(), thing.id());
        self.shares(|me, held| held.grant(me, thing, to, actions))
    }

    pub(super) fn do_grants(&mut self, thing: &Resource) -> Answer<Vec<Share>> {
        reference(thing.kind(), thing.id())?;
        self.shares(|me, held| held.grants(me, thing.kind(), thing.id()))
    }

    pub(super) fn do_revoke(&mut self, share: i64) -> Answer<()> {
        self.shares(|me, held| held.revoke(me, share))
    }

    pub(super) fn do_register_shared(
        &mut self,
        kind: &str,
        id: &str,
        members: &[(Grantee, &[&str])],
    ) -> Answer<()> {
        reference(kind, id)?;
        declared(kind, &[])?;
        for (_, actions) in members {
            shareable(kind, actions)?;
        }
        self.shares(|_, held| held.register_shared(kind, id, members))
    }

    pub(super) fn do_accessible(
        &mut self,
        kind: &str,
        action: &str,
        after: Option<&str>,
        limit: u32,
    ) -> Answer<(Vec<Held>, Option<String>)> {
        declared(kind, &[action])?;
        self.shares(|me, held| Ok(held.accessible(me, kind, action, after, limit)))
    }

    pub(super) fn do_my_actions(&mut self, thing: &Resource) -> Answer<Vec<String>> {
        reference(thing.kind(), thing.id())?;
        declared(thing.kind(), &[])?;
        let mut all = inventory::iter::<DeclaredResource>.into_iter();
        let found = all.find(|resource| resource.name == thing.kind());
        let actions = found.map_or(&[][..], |resource| resource.actions);
        self.shares(|me, held| {
            let may = actions.iter().copied();
            let may = may.filter(|action| held.may(me, thing.kind(), thing.id(), action));
            Ok(may.map(str::to_owned).collect())
        })
    }

    pub(super) fn do_allowed(
        &mut self,
        kind: &str,
        id: &str,
        action: &str,
        people: &[String],
    ) -> Answer<Vec<String>> {
        reference(kind, id)?;
        declared(kind, &[action])?;
        asked_people(people.len())?;
        let caller = self.state.borrow().actor.id.clone();
        let stand_ins = self.services.0.borrow();
        let held = &stand_ins.sharing;
        if !stand_ins.background && !held.has_any(&caller, kind, id) {
            let message = "the caller needs a right on the thing";
            return Err(Fault::new(FaultKind::NotFound, message));
        }
        let holders = held.people_on(kind, id, users(&stand_ins, caller));
        let may = people.iter().filter(|person| {
            let mut found = holders.iter().filter(|one| one.person == **person);
            found.any(|one| one.actions.iter().any(|may| may == action))
        });
        Ok(may.cloned().collect())
    }

    pub(super) fn do_people_on(
        &mut self,
        thing: &Resource,
        action: Option<&str>,
        after: Option<&str>,
        limit: u32,
    ) -> Answer<(Vec<PersonActions>, Option<String>)> {
        let (kind, id) = (thing.kind(), thing.id());
        reference(kind, id)?;
        declared(kind, action.as_slice())?;
        let caller = self.state.borrow().actor.id.clone();
        let stand_ins = self.services.0.borrow();
        let held = &stand_ins.sharing;
        let is_hidden = !stand_ins.background && !held.has_any(&caller, kind, id);
        if is_hidden || !held.is_registered(kind, id) {
            return Err(Fault::new(FaultKind::NotFound, "not found"));
        }
        let mut people = held.people_on(kind, id, users(&stand_ins, caller));
        people
            .retain(|one| action.is_none_or(|action| one.actions.iter().any(|may| may == action)));
        let start = after.map_or(0, |after| {
            let found = people.iter().position(|one| one.person == after);
            found.map_or(people.len(), |at| at + 1)
        });
        let rest = people.split_off(start);
        let limit = usize::try_from(limit).unwrap_or(usize::MAX);
        let page: Vec<PersonActions> = rest.iter().take(limit).cloned().collect();
        let last = page.last().map(|one| one.person.clone());
        Ok((page, last.filter(|_| rest.len() > limit)))
    }
}
