//! Account names and confirmed email addresses of the people.

use std::collections::BTreeMap;

use super::StandIns;
use crate::directory::{Party, PartyKind};

const MAILTO: &str = "mailto:";

#[derive(Clone, Default)]
pub(in crate::testing) struct Account {
    name: Option<String>,
    address: Option<String>,
}

pub(in crate::testing) type Accounts = BTreeMap<String, Account>;

fn same(one: Option<&String>, other: &str) -> bool {
    one.is_some_and(|text| text.to_lowercase() == other)
}

impl StandIns {
    /// Gives a person an account name. Without one it is their id.
    pub fn name_account(&mut self, person: &str, name: &str) {
        self.accounts.entry(person.to_owned()).or_default().name = Some(name.to_owned());
    }

    /// Gives a person an email address the administrator has confirmed.
    pub fn confirm_address(&mut self, person: &str, address: &str) {
        self.accounts.entry(person.to_owned()).or_default().address = Some(address.to_owned());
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

    pub(super) fn account_of(&self, person: &str) -> Option<String> {
        let known = self.everybody().any(|party| party.id == person);
        known.then(|| self.account(person))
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
