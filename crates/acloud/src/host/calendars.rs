//! Stands in for the calendars and address books of the server.

use super::Answer;
use super::native::{not_offered, with};
use crate::Timestamp;
use crate::collections::scheduling::{FreeBusy, Invitation, Rsvp};
use crate::collections::{
    Applied, Category, Collection, Delta, Details, Entries, Fetched, Filter, Key, Kind, ObjectPage,
    Operation, Role, Share, Span,
};
use crate::sharing::Grantee;

/// See `acloud::testing`.
pub trait Calendars {
    fn all(&mut self, _kind: Kind) -> Answer<Vec<Collection>> {
        not_offered()
    }
    fn create(&mut self, _kind: Kind, _details: &Details) -> Answer<Collection> {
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
    fn between(
        &mut self,
        _collections: &[&str],
        _start: Timestamp,
        _end: Timestamp,
        _after: Option<&str>,
    ) -> Answer<Span> {
        not_offered()
    }
    fn changes(&mut self, _collection: &str, _token: Option<&str>, _limit: u32) -> Answer<Delta> {
        not_offered()
    }
    fn apply(&mut self, _operations: &[Operation], _quietly: bool) -> Answer<Applied> {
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
    fn respond(&mut self, _key: &Key, _answer: Rsvp) -> Answer<Applied> {
        not_offered()
    }
    fn invitations(&mut self, _limit: u32) -> Answer<Vec<Invitation>> {
        not_offered()
    }
    fn addresses(&mut self, _people: &[&str]) -> Answer<Vec<String>> {
        not_offered()
    }
    fn my_addresses(&mut self) -> Answer<Vec<String>> {
        not_offered()
    }
    fn free_busy(
        &mut self,
        _people: &[&str],
        _start: Timestamp,
        _end: Timestamp,
    ) -> Answer<Vec<FreeBusy>> {
        not_offered()
    }
}

pub(crate) fn collections_all(kind: Kind) -> Answer<Vec<Collection>> {
    with((kind,), |host| match host.calendars() {
        Some(calendars) => calendars.all(kind),
        None => not_offered(),
    })
}

pub(crate) fn collection_create(kind: Kind, details: &Details) -> Answer<Collection> {
    with((kind, details), |host| match host.calendars() {
        Some(calendars) => calendars.create(kind, details),
        None => not_offered(),
    })
}

pub(crate) fn collection_update(collection: &str, details: &Details) -> Answer<Collection> {
    with((collection, details), |host| match host.calendars() {
        Some(calendars) => calendars.update(collection, details),
        None => not_offered(),
    })
}

pub(crate) fn collection_delete(collection: &str) -> Answer<()> {
    with((collection,), |host| match host.calendars() {
        Some(calendars) => calendars.delete(collection),
        None => not_offered(),
    })
}

pub(crate) fn collection_entries(
    collections: &[&str],
    filter: &Filter,
    after: Option<&str>,
    limit: u32,
) -> Answer<Entries> {
    with((collections, filter, after, limit), |host| {
        match host.calendars() {
            Some(calendars) => calendars.entries(collections, filter, after, limit),
            None => not_offered(),
        }
    })
}

pub(crate) fn collection_categories(collections: &[&str]) -> Answer<Vec<Category>> {
    with((collections,), |host| match host.calendars() {
        Some(calendars) => calendars.categories(collections),
        None => not_offered(),
    })
}

pub(crate) fn collection_objects(
    collection: &str,
    after: Option<&str>,
    limit: u32,
) -> Answer<ObjectPage> {
    with((collection, after, limit), |host| match host.calendars() {
        Some(calendars) => calendars.objects(collection, after, limit),
        None => not_offered(),
    })
}

pub(crate) fn collection_get(keys: &[Key]) -> Answer<Fetched> {
    with((keys,), |host| match host.calendars() {
        Some(calendars) => calendars.get(keys),
        None => not_offered(),
    })
}

pub(crate) fn collection_between(
    collections: &[&str],
    start: Timestamp,
    end: Timestamp,
    after: Option<&str>,
) -> Answer<Span> {
    with((collections, start, end, after), |host| {
        match host.calendars() {
            Some(calendars) => calendars.between(collections, start, end, after),
            None => not_offered(),
        }
    })
}

pub(crate) fn collection_changes(
    collection: &str,
    token: Option<&str>,
    limit: u32,
) -> Answer<Delta> {
    with((collection, token, limit), |host| match host.calendars() {
        Some(calendars) => calendars.changes(collection, token, limit),
        None => not_offered(),
    })
}

pub(crate) fn collection_apply(operations: &[Operation], quietly: bool) -> Answer<Applied> {
    with((operations, quietly), |host| match host.calendars() {
        Some(calendars) => calendars.apply(operations, quietly),
        None => not_offered(),
    })
}

pub(crate) fn collection_shares(collection: &str) -> Answer<Vec<Share>> {
    with((collection,), |host| match host.calendars() {
        Some(calendars) => calendars.shares(collection),
        None => not_offered(),
    })
}

pub(crate) fn collection_grant(collection: &str, grantee: &Grantee, role: Role) -> Answer<Share> {
    with((collection, grantee, role), |host| match host.calendars() {
        Some(calendars) => calendars.grant(collection, grantee, role),
        None => not_offered(),
    })
}

pub(crate) fn collection_revoke(collection: &str, share: &str) -> Answer<()> {
    with((collection, share), |host| match host.calendars() {
        Some(calendars) => calendars.revoke(collection, share),
        None => not_offered(),
    })
}

pub(crate) fn collection_leave(collection: &str) -> Answer<()> {
    with((collection,), |host| match host.calendars() {
        Some(calendars) => calendars.leave(collection),
        None => not_offered(),
    })
}

pub(crate) fn respond(key: &Key, answer: Rsvp) -> Answer<Applied> {
    with((key, answer), |host| match host.calendars() {
        Some(calendars) => calendars.respond(key, answer),
        None => not_offered(),
    })
}

pub(crate) fn invitations(limit: u32) -> Answer<Vec<Invitation>> {
    with((limit,), |host| match host.calendars() {
        Some(calendars) => calendars.invitations(limit),
        None => not_offered(),
    })
}

pub(crate) fn addresses(people: &[&str]) -> Answer<Vec<String>> {
    with((people,), |host| match host.calendars() {
        Some(calendars) => calendars.addresses(people),
        None => not_offered(),
    })
}

pub(crate) fn my_addresses() -> Answer<Vec<String>> {
    with((), |host| match host.calendars() {
        Some(calendars) => calendars.my_addresses(),
        None => not_offered(),
    })
}

pub(crate) fn free_busy(
    people: &[&str],
    start: Timestamp,
    end: Timestamp,
) -> Answer<Vec<FreeBusy>> {
    with((people, start, end), |host| match host.calendars() {
        Some(calendars) => calendars.free_busy(people, start, end),
        None => not_offered(),
    })
}
