//! Account names and confirmed email addresses of the people.

use std::collections::BTreeMap;

use super::StandIns;
use crate::directory::{Party, PartyKind, Position};
use crate::host::{Fault, FaultKind};

const MAILTO: &str = "mailto:";
const MEMBERS: u32 = 200;

#[derive(Clone, Default)]
pub(in crate::testing) struct Account {
    name: Option<String>,
    address: Option<String>,
    time_zone: Option<String>,
    pub(super) is_administrator: bool,
    pub(super) position: Position,
    /// Whether single sign-on delivers the title and the department.
    pub(super) delivered: (bool, bool),
}

pub(in crate::testing) type Accounts = BTreeMap<String, Account>;

fn same(one: Option<&String>, other: &str) -> bool {
    one.is_some_and(|text| text.to_lowercase() == other)
}

/// The server counts people, so their ids have the order of numbers.
fn place(id: &str) -> (i64, &str) {
    (id.parse().unwrap_or(i64::MAX), id)
}

impl StandIns {
    /// Someone joined or left a group that was added before. Deliver
    /// `platform::GROUP_CHANGED` for the plugin to hear of it.
    pub fn set_members(&mut self, group: &str, members: &[&str]) {
        let members = members.iter().map(|member| (*member).to_owned());
        self.sharing
            .groups
            .insert(group.to_owned(), members.collect());
    }

    pub(super) fn members_of(
        &self,
        group: &str,
        after: Option<&str>,
        limit: u32,
    ) -> Result<Vec<Party>, Fault> {
        let members = self.sharing.groups.get(group);
        let is_theirs = match self.background {
            true => self.sharing.is_given(group),
            false => {
                let mine = self.accounts.get(&self.acting);
                mine.is_some_and(|mine| mine.is_administrator)
                    || members.is_some_and(|members| members.contains(&self.acting))
            }
        };
        if !is_theirs {
            let message = "a person reads their own groups, a job those something is shared with";
            return Err(Fault::new(FaultKind::Denied, message));
        }
        let members = members.ok_or_else(|| Fault::new(FaultKind::NotFound, ""))?;
        let from = after.map(place);
        let known = self.everybody().filter(|person| {
            members.contains(&person.id) && from.is_none_or(|from| place(&person.id) > from)
        });
        let mut found: Vec<Party> = known.collect();
        found.sort_by(|one, other| place(&one.id).cmp(&place(&other.id)));
        found.dedup_by(|one, other| one.id == other.id);
        found.truncate(limit.min(MEMBERS) as usize);
        Ok(found)
    }

    /// Makes a person an administrator of the cloud, who reads every group.
    pub fn make_administrator(&mut self, person: &str) {
        let account = self.accounts.entry(person.to_owned()).or_default();
        account.is_administrator = true;
    }

    /// Gives a person an account name. Without one it is their id.
    pub fn name_account(&mut self, person: &str, name: &str) {
        self.accounts.entry(person.to_owned()).or_default().name = Some(name.to_owned());
    }

    /// Gives a person an email address the administrator has confirmed.
    pub fn confirm_address(&mut self, person: &str, address: &str) {
        self.accounts.entry(person.to_owned()).or_default().address = Some(address.to_owned());
    }

    /// Sets the time zone a person keeps, such as `Europe/Berlin`, as
    /// [`me`](crate::me) and [`time_zones`](crate::directory::time_zones) give it. An
    /// empty one is none.
    pub fn set_time_zone(&mut self, person: &str, zone: &str) {
        let zone = Some(zone.to_owned()).filter(|zone| !zone.is_empty());
        self.accounts
            .entry(person.to_owned())
            .or_default()
            .time_zone = zone;
    }

    pub(in crate::testing) fn time_zone(&self, person: &str) -> Option<String> {
        self.accounts.get(person)?.time_zone.clone()
    }

    pub(super) fn zone_shown(&self, person: &str) -> Option<String> {
        let is_shown = match self.background {
            true => self.sharing.has_anything(person),
            false => self.is_known(person),
        };
        self.time_zone(person).filter(|_| is_shown)
    }

    pub(in crate::testing) fn account(&self, person: &str) -> String {
        let named = self.accounts.get(person).and_then(|held| held.name.clone());
        named.unwrap_or_else(|| person.to_owned())
    }

    pub(super) fn confirmed_address(&self, person: &str) -> Option<String> {
        self.accounts.get(person)?.address.clone()
    }

    fn everybody(&self) -> impl Iterator<Item = Party> {
        let me = Party {
            kind: PartyKind::User,
            id: self.acting.clone(),
            name: self.acting_name.clone(),
        };
        let users = self.people.iter().filter(|p| p.kind == PartyKind::User);
        users.cloned().chain([me])
    }

    pub(super) fn is_known(&self, person: &str) -> bool {
        self.everybody().any(|party| party.id == person)
    }

    pub(super) fn account_of(&self, person: &str) -> Option<String> {
        self.is_known(person).then(|| self.account(person))
    }

    pub(super) fn at_address(&self, address: &str) -> Option<Party> {
        let wanted = address.trim().to_lowercase();
        let (wanted, is_mail) = match wanted.strip_prefix(MAILTO) {
            Some(mail) => (mail, true),
            None => (wanted.as_str(), false),
        };
        let named = |party: &Party| !is_mail && self.account(&party.id).to_lowercase() == wanted;
        let mailed = |party: &Party| {
            let held = self.accounts.get(&party.id);
            same(held.and_then(|held| held.address.as_ref()), wanted)
        };
        let by_mail = self.everybody().find(mailed);
        by_mail.or_else(|| self.everybody().find(named))
    }
}
