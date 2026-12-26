//! Who may do what with a thing of a plugin.

mod list;
mod live;
mod people;

use std::fmt;
use std::panic::Location;

use serde::Serialize;

use crate::error::at;
use crate::host;
use crate::{Error, Result};

pub use list::{Held, accessible};
#[cfg(all(feature = "testing", not(target_family = "wasm")))]
pub(crate) use live::INLINE_STATE;
#[cfg(all(feature = "testing", not(target_family = "wasm")))]
pub(crate) use live::MOST_STATE;
pub use live::{Guard, Live, LiveDocument, Right};
pub use people::PersonActions;

/// How many people the server answers about at once.
const PEOPLE_AT_ONCE: usize = 100;

/// A thing that can be shared, such as one note.
#[derive(serde::Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Resource {
    owner: String,
    kind: String,
    id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum Grantee {
    User(String),
    Group(String),
    /// Every person who can sign in.
    Everyone,
}

/// One permission given to a user or a group.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Share {
    pub id: i64,
    pub grantee: Grantee,
    pub actions: Vec<String>,
}

impl Resource {
    /// A thing of the plugin named `owner`.
    pub fn new(owner: &str, kind: &str, id: impl fmt::Display) -> Self {
        Self {
            owner: owner.to_owned(),
            kind: kind.to_owned(),
            id: id.to_string(),
        }
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn kind(&self) -> &str {
        &self.kind
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    /// Records the caller as the owner. Do this once, when the thing is created.
    #[track_caller]
    pub fn register(&self) -> Result<()> {
        at(host::register(&self.kind, &self.id), Location::caller())
    }

    /// Makes a thing that belongs to nobody alone. The members start with their
    /// actions, and one of them needs the action `share`.
    #[track_caller]
    pub fn register_shared(&self, members: &[(Grantee, &[&str])]) -> Result<()> {
        let location = Location::caller();
        at(
            host::register_shared(&self.kind, &self.id, members),
            location,
        )
    }

    /// Forgets the owner and every share.
    #[track_caller]
    pub fn unregister(&self) -> Result<()> {
        at(host::unregister(&self.kind, &self.id), Location::caller())
    }

    #[track_caller]
    pub fn transfer(&self, new_owner: &str) -> Result<()> {
        let location = Location::caller();
        at(host::transfer(&self.kind, &self.id, new_owner), location)
    }

    /// Whether the caller may do `action`.
    #[track_caller]
    pub fn can(&self, action: &str) -> Result<bool> {
        at(host::check(self, action), Location::caller())
    }

    /// Everything the caller may do, in the order of the declaration. One
    /// question instead of one for each action.
    #[track_caller]
    pub fn my_actions(&self) -> Result<Vec<String>> {
        at(host::my_actions(self), Location::caller())
    }

    /// Fails with status 403 unless the caller may do `action`.
    #[track_caller]
    pub fn require(&self, action: &str) -> Result<()> {
        if self.can(action)? {
            Ok(())
        } else {
            Err(Error::denied())
        }
    }

    /// Which of `people` may do `action`. The caller needs a right on the thing:
    /// one who holds nothing on it gets `not-found`, not `denied`.
    /// To get everyone who may, ask [`people`](Self::people).
    #[track_caller]
    pub fn who_may(&self, action: &str, people: &[String]) -> Result<Vec<String>> {
        let location = Location::caller();
        let mut found = Vec::new();
        for chunk in people.chunks(PEOPLE_AT_ONCE) {
            let answer = host::allowed(&self.kind, &self.id, action, chunk);
            found.extend(at(answer, location)?);
        }
        Ok(found)
    }

    #[track_caller]
    pub fn share(&self, to: &Grantee, actions: &[&str]) -> Result<Share> {
        at(host::grant(self, to, actions), Location::caller())
    }

    #[track_caller]
    pub fn shares(&self) -> Result<Vec<Share>> {
        at(host::grants(self), Location::caller())
    }
}

/// Takes back one share.
#[track_caller]
pub fn revoke(share: i64) -> Result<()> {
    at(host::revoke(share), Location::caller())
}
