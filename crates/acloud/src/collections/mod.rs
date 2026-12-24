//! The address books of the person, the same ones their phone
//! syncs. Everything happens with their rights.
//!
//! Changes take effect at once, also if the request fails later.

mod types;

use std::panic::Location;

pub use types::{
    Category, Collection, Delta, Details, Entries, Entry, Fetched, Filter, Key, Object, ObjectPage,
    Operation, Role, Share, Version, Written,
};

use crate::error::at;
use crate::sharing::Grantee;
use crate::{Result, db, host};

/// Every address book the person can see. Their own default one is
/// made if there is none.
#[track_caller]
pub fn all() -> Result<Vec<Collection>> {
    at(host::collections_all(), Location::caller())
}

#[track_caller]
pub fn create(details: &Details) -> Result<Collection> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::collection_create(details), location)
}

#[track_caller]
pub fn update(collection: &str, details: &Details) -> Result<Collection> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::collection_update(collection, details), location)
}

#[track_caller]
pub fn delete(collection: &str) -> Result<()> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::collection_delete(collection), location)
}

/// Titles of objects, a page at a time.
#[track_caller]
pub fn entries(
    collections: &[&str],
    filter: &Filter,
    after: Option<&str>,
    limit: u32,
) -> Result<Entries> {
    let found = host::collection_entries(collections, filter, after, limit);
    at(found, Location::caller())
}

#[track_caller]
pub fn categories(collections: &[&str]) -> Result<Vec<Category>> {
    at(host::collection_categories(collections), Location::caller())
}

#[track_caller]
pub fn objects(collection: &str, after: Option<&str>, limit: u32) -> Result<ObjectPage> {
    let found = host::collection_objects(collection, after, limit);
    at(found, Location::caller())
}

/// The objects with these keys, at most 200.
#[track_caller]
pub fn get(keys: &[Key]) -> Result<Fetched> {
    at(host::collection_get(keys), Location::caller())
}

/// What changed since `token`, or everything without one.
#[track_caller]
pub fn changes(collection: &str, token: Option<&str>, limit: u32) -> Result<Delta> {
    let found = host::collection_changes(collection, token, limit);
    at(found, Location::caller())
}

/// Changes to objects that are saved together or not at all, at most 200.
#[derive(Clone, Debug, Default)]
#[must_use = "nothing changes until apply"]
pub struct Batch {
    operations: Vec<Operation>,
}

impl Batch {
    pub fn new() -> Self {
        Self::default()
    }

    /// A new object. `uid` is the `UID` written in `data`.
    pub fn add(self, collection: &str, uid: &str, data: impl Into<String>) -> Self {
        let key = Key::new(collection, uid);
        self.with(Operation::Put {
            key,
            data: data.into(),
            etag: None,
        })
    }

    /// Replaces the version that was read: an `&Object`, or a [`Version`] the
    /// plugin kept.
    pub fn replace(self, version: impl Into<Version>, data: impl Into<String>) -> Self {
        let Version { key, etag } = version.into();
        self.with(Operation::Put {
            key,
            data: data.into(),
            etag: Some(etag),
        })
    }

    pub fn remove(self, version: impl Into<Version>) -> Self {
        let Version { key, etag } = version.into();
        self.with(Operation::Remove { key, etag })
    }

    /// Into another collection of the same owner.
    pub fn move_to(self, version: impl Into<Version>, collection: &str) -> Self {
        let Version { key, etag } = version.into();
        self.with(Operation::Move {
            key,
            etag,
            target: collection.to_owned(),
        })
    }

    fn with(mut self, operation: Operation) -> Self {
        self.operations.push(operation);
        self
    }

    #[track_caller]
    pub fn apply(self) -> Result<Vec<Written>> {
        let location = Location::caller();
        db::changing(location)?;
        at(host::collection_apply(&self.operations), location)
    }
}

#[track_caller]
pub fn shares(collection: &str) -> Result<Vec<Share>> {
    at(host::collection_shares(collection), Location::caller())
}

#[track_caller]
pub fn grant(collection: &str, grantee: &Grantee, role: Role) -> Result<Share> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::collection_grant(collection, grantee, role), location)
}

#[track_caller]
pub fn revoke(collection: &str, share: &str) -> Result<()> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::collection_revoke(collection, share), location)
}

/// Removes a collection somebody shared from the person's list.
#[track_caller]
pub fn leave(collection: &str) -> Result<()> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::collection_leave(collection), location)
}
