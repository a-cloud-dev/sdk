//! Finds people and groups the person who asks may see, to share something with.

use std::panic::Location;

use serde::Serialize;

use crate::host::Fault;
use crate::sharing::Grantee;
use crate::{Result, error::at, host};

const AT_ONCE: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum PartyKind {
    User,
    Group,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Party {
    pub kind: PartyKind,
    pub id: String,
    pub name: String,
}

impl Party {
    /// To give this person or group a right.
    pub fn grantee(&self) -> Grantee {
        match self.kind {
            PartyKind::User => Grantee::User(self.id.clone()),
            PartyKind::Group => Grantee::Group(self.id.clone()),
        }
    }
}

#[track_caller]
pub fn find(text: &str, limit: u32) -> Result<Vec<Party>> {
    at(host::find(text, limit), Location::caller())
}

/// The names of people and groups whose ids are already known, such as those a
/// thing is shared with. Unknown and invisible ones are missing.
#[track_caller]
pub fn lookup(parties: &[Grantee]) -> Result<Vec<Party>> {
    let location = Location::caller();
    let mut found = Vec::new();
    for chunk in parties.chunks(AT_ONCE) {
        found.extend(at(host::party_lookup(chunk), location)?);
    }
    Ok(found)
}

/// The names these people sign in with, in the same order. `None` for ids nobody
/// has and for people the person who asks may not see.
#[track_caller]
pub fn accounts(people: &[&str]) -> Result<Vec<Option<String>>> {
    in_chunks(people, host::accounts, Location::caller())
}

/// Whom these addresses belong to, in the same order: `mailto:b@example.org`,
/// `b@example.org` or an account name. An email address counts once an
/// administrator or a verified sign-in has confirmed it, and then wins over an
/// account name that looks the same. `None` does not tell
/// whether nobody has the address or the person who asks may not see them.
#[track_caller]
pub fn by_address(addresses: &[&str]) -> Result<Vec<Option<Party>>> {
    in_chunks(addresses, host::by_address, Location::caller())
}

fn in_chunks<T, Ask>(
    asked: &[&str],
    ask: Ask,
    location: &'static Location<'static>,
) -> Result<Vec<Option<T>>>
where
    Ask: Fn(&[String]) -> Result<Vec<Option<T>>, Fault>,
{
    let mut found = Vec::with_capacity(asked.len());
    for chunk in asked.chunks(AT_ONCE) {
        let chunk: Vec<String> = chunk.iter().map(|one| (*one).to_owned()).collect();
        found.extend(at(ask(&chunk), location)?);
    }
    Ok(found)
}
