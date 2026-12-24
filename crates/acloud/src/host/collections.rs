//! Stands in for the address books of the server.

use super::Answer;
use super::native::{not_offered, with};
use crate::collections::{
    Category, Collection, Delta, Details, Entries, Fetched, Filter, Key, ObjectPage, Operation,
    Role, Share, Written,
};
use crate::sharing::Grantee;

/// See `acloud::testing`.
pub trait Collections {
    fn all(&mut self) -> Answer<Vec<Collection>> {
        not_offered()
    }
    fn create(&mut self, _details: &Details) -> Answer<Collection> {
        not_offered()
    }
    fn update(&mut self, _collection: &str, _details: &Details) -> Answer<Collection> {
        not_offered()
    }
    fn delete(&mut self, _collection: &str) -> Answer<()> {
        not_offered()
    }
    fn entries(
        &mut self,
        _collections: &[&str],
        _filter: &Filter,
        _after: Option<&str>,
        _limit: u32,
    ) -> Answer<Entries> {
        not_offered()
    }
    fn categories(&mut self, _collections: &[&str]) -> Answer<Vec<Category>> {
        not_offered()
    }
    fn objects(
        &mut self,
        _collection: &str,
        _after: Option<&str>,
        _limit: u32,
    ) -> Answer<ObjectPage> {
        not_offered()
    }
    fn get(&mut self, _keys: &[Key]) -> Answer<Fetched> {
        not_offered()
    }
    fn changes(&mut self, _collection: &str, _token: Option<&str>, _limit: u32) -> Answer<Delta> {
        not_offered()
    }
    fn apply(&mut self, _operations: &[Operation]) -> Answer<Vec<Written>> {
        not_offered()
    }
    fn shares(&mut self, _collection: &str) -> Answer<Vec<Share>> {
        not_offered()
    }
    fn grant(&mut self, _collection: &str, _grantee: &Grantee, _role: Role) -> Answer<Share> {
        not_offered()
    }
    fn revoke(&mut self, _collection: &str, _share: &str) -> Answer<()> {
        not_offered()
    }
    fn leave(&mut self, _collection: &str) -> Answer<()> {
        not_offered()
    }
}

pub(crate) fn collections_all() -> Answer<Vec<Collection>> {
    with((), |host| match host.collections() {
        Some(held) => held.all(),
        None => not_offered(),
    })
}

pub(crate) fn collection_create(details: &Details) -> Answer<Collection> {
    with((), |host| match host.collections() {
        Some(held) => held.create(details),
        None => not_offered(),
    })
}

pub(crate) fn collection_update(collection: &str, details: &Details) -> Answer<Collection> {
    with((details,), |host| match host.collections() {
        Some(held) => held.update(collection, details),
        None => not_offered(),
    })
}

pub(crate) fn collection_delete(collection: &str) -> Answer<()> {
    with((), |host| match host.collections() {
        Some(held) => held.delete(collection),
        None => not_offered(),
    })
}

pub(crate) fn collection_entries(
    collections: &[&str],
    filter: &Filter,
    after: Option<&str>,
    limit: u32,
) -> Answer<Entries> {
    with((filter, after, limit), |host| match host.collections() {
        Some(held) => held.entries(collections, filter, after, limit),
        None => not_offered(),
    })
}

pub(crate) fn collection_categories(collections: &[&str]) -> Answer<Vec<Category>> {
    with((), |host| match host.collections() {
        Some(held) => held.categories(collections),
        None => not_offered(),
    })
}

pub(crate) fn collection_objects(
    collection: &str,
    after: Option<&str>,
    limit: u32,
) -> Answer<ObjectPage> {
    with((after, limit), |host| match host.collections() {
        Some(held) => held.objects(collection, after, limit),
        None => not_offered(),
    })
}

pub(crate) fn collection_get(keys: &[Key]) -> Answer<Fetched> {
    with((), |host| match host.collections() {
        Some(held) => held.get(keys),
        None => not_offered(),
    })
}

pub(crate) fn collection_changes(
    collection: &str,
    token: Option<&str>,
    limit: u32,
) -> Answer<Delta> {
    with((token, limit), |host| match host.collections() {
        Some(held) => held.changes(collection, token, limit),
        None => not_offered(),
    })
}

pub(crate) fn collection_apply(operations: &[Operation]) -> Answer<Vec<Written>> {
    with((), |host| match host.collections() {
        Some(held) => held.apply(operations),
        None => not_offered(),
    })
}

pub(crate) fn collection_shares(collection: &str) -> Answer<Vec<Share>> {
    with((), |host| match host.collections() {
        Some(held) => held.shares(collection),
        None => not_offered(),
    })
}

pub(crate) fn collection_grant(collection: &str, grantee: &Grantee, role: Role) -> Answer<Share> {
    with((grantee, role), |host| match host.collections() {
        Some(held) => held.grant(collection, grantee, role),
        None => not_offered(),
    })
}

pub(crate) fn collection_revoke(collection: &str, share: &str) -> Answer<()> {
    with((share,), |host| match host.collections() {
        Some(held) => held.revoke(collection, share),
        None => not_offered(),
    })
}

pub(crate) fn collection_leave(collection: &str) -> Answer<()> {
    with((), |host| match host.collections() {
        Some(held) => held.leave(collection),
        None => not_offered(),
    })
}
