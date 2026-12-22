//! Who may do what with a thing of a plugin.

use std::fmt;
use std::panic::Location;

use serde::Serialize;

use crate::host::{self, Fault};
use crate::{Error, Result};

/// A thing that can be shared, such as one note.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resource {
    owner: String,
    kind: String,
    id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Grantee {
    User(String),
    Group(String),
}

/// One permission given to a user or a group.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Share {
    pub id: i64,
    pub grantee: Grantee,
    pub actions: Vec<String>,
}

fn at<T>(answer: Result<T, Fault>, location: &Location<'_>) -> Result<T> {
    answer.map_err(|fault| Error::at(fault, location))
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

    /// Fails with status 403 unless the caller may do `action`.
    #[track_caller]
    pub fn require(&self, action: &str) -> Result<()> {
        if self.can(action)? {
            Ok(())
        } else {
            Err(Error::denied())
        }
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
