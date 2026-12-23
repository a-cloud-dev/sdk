//! Finds people and groups the person who asks may see, to share something with.

use std::panic::Location;

use serde::Serialize;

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
