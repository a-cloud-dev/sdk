use super::bindings::acloud::platform::collections as wit;

use crate::collections::{
    Category, Collection, Delta, Details, Entries, Entry, Fetched, Filter, Key, Object, ObjectPage,
    Operation, Role, Share, Written,
};
use crate::sharing::Grantee;

type Answer<T> = Result<T, super::Fault>;

fn role_out(role: Role) -> wit::Role {
    match role {
        Role::View => wit::Role::View,
        Role::Edit => wit::Role::Edit,
        Role::Manage => wit::Role::Manage,
        Role::Owner => wit::Role::Owner,
    }
}

fn role_in(role: wit::Role) -> Role {
    match role {
        wit::Role::View => Role::View,
        wit::Role::Edit => Role::Edit,
        wit::Role::Manage => Role::Manage,
        wit::Role::Owner => Role::Owner,
    }
}

fn key_out(key: &Key) -> wit::ObjectKey {
    wit::ObjectKey {
        collection: key.collection.clone(),
        uid: key.uid.clone(),
    }
}

fn key_in(key: wit::ObjectKey) -> Key {
    Key {
        collection: key.collection,
        uid: key.uid,
    }
}

fn collection(found: wit::Collection) -> Collection {
    Collection {
        id: found.id,
        name: found.name,
        description: found.description,
        color: found.color,
        role: role_in(found.role),
        owner: found.owner,
        owner_name: found.owner_name,
        is_default: found.is_default,
        token: found.token,
    }
}

fn details(details: &Details) -> wit::Details {
    wit::Details {
        name: details.name.clone(),
        description: details.description.clone(),
        color: details.color.clone(),
    }
}

fn object(found: wit::Object) -> Object {
    Object {
        key: key_in(found.key),
        etag: found.etag,
        data: found.data,
    }
}

fn objects(found: Vec<wit::Object>) -> Vec<Object> {
    found.into_iter().map(object).collect()
}

fn operation(operation: &Operation) -> wit::Operation {
    match operation {
        Operation::Put { key, data, etag } => wit::Operation::Put(wit::Put {
            key: key_out(key),
            data: data.clone(),
            etag: etag.clone(),
        }),
        Operation::Remove { key, etag } => wit::Operation::Remove(wit::Removal {
            key: key_out(key),
            etag: etag.clone(),
        }),
        Operation::Move { key, etag, target } => wit::Operation::Move(wit::Move {
            key: key_out(key),
            etag: etag.clone(),
            target: target.clone(),
        }),
    }
}

fn written(item: wit::Written) -> Written {
    Written {
        key: key_in(item.key),
        etag: item.etag,
    }
}

fn share(found: wit::Share) -> Share {
    Share {
        id: found.id,
        grantee: match found.grantee {
            wit::Grantee::User(id) => Grantee::User(id),
            wit::Grantee::Group(id) => Grantee::Group(id),
        },
        name: found.name,
        role: role_in(found.role),
    }
}

pub(crate) fn collections_all() -> Answer<Vec<Collection>> {
    let found = wit::all()?;
    Ok(found.into_iter().map(collection).collect())
}

pub(crate) fn collection_create(wanted: &Details) -> Answer<Collection> {
    Ok(collection(wit::create(&details(wanted))?))
}

pub(crate) fn collection_update(id: &str, wanted: &Details) -> Answer<Collection> {
    Ok(collection(wit::update(id, &details(wanted))?))
}

pub(crate) fn collection_delete(id: &str) -> Answer<()> {
    Ok(wit::delete(id)?)
}

fn texts(found: &[&str]) -> Vec<String> {
    found.iter().map(|text| (*text).to_owned()).collect()
}

pub(crate) fn collection_entries(
    collections: &[&str],
    filter: &Filter,
    after: Option<&str>,
    limit: u32,
) -> Answer<Entries> {
    let filter = wit::Filter {
        text: filter.text.clone(),
        category: filter.category.clone(),
    };
    let found = wit::entries(&texts(collections), &filter, after, limit)?;
    let entry = |item: wit::Entry| Entry {
        key: key_in(item.key),
        etag: item.etag,
        title: item.title,
    };
    Ok(Entries {
        items: found.items.into_iter().map(entry).collect(),
        total: found.total,
        next: found.next,
    })
}

pub(crate) fn collection_categories(collections: &[&str]) -> Answer<Vec<Category>> {
    let category = |item: wit::Category| Category {
        name: item.name,
        count: item.count,
    };
    let found = wit::categories(&texts(collections))?;
    Ok(found.into_iter().map(category).collect())
}

pub(crate) fn collection_objects(id: &str, after: Option<&str>, limit: u32) -> Answer<ObjectPage> {
    let found = wit::objects(id, after, limit)?;
    Ok(ObjectPage {
        items: objects(found.items),
        next: found.next,
    })
}

pub(crate) fn collection_get(keys: &[Key]) -> Answer<Fetched> {
    let keys: Vec<_> = keys.iter().map(key_out).collect();
    let found = wit::get(&keys)?;
    Ok(Fetched {
        items: objects(found.items),
        rest: found.rest.into_iter().map(key_in).collect(),
    })
}

pub(crate) fn collection_changes(id: &str, token: Option<&str>, limit: u32) -> Answer<Delta> {
    let found = wit::changes(id, token, limit)?;
    Ok(Delta {
        changed: objects(found.changed),
        removed: found.removed,
        token: found.token,
        more: found.more,
    })
}

pub(crate) fn collection_apply(operations: &[Operation]) -> Answer<Vec<Written>> {
    let operations: Vec<_> = operations.iter().map(operation).collect();
    Ok(wit::apply(&operations)?.into_iter().map(written).collect())
}

pub(crate) fn collection_shares(id: &str) -> Answer<Vec<Share>> {
    Ok(wit::shares(id)?.into_iter().map(share).collect())
}

const NOT_EVERYONE: &str = "share an address book with people or groups";

pub(crate) fn collection_grant(id: &str, grantee: &Grantee, role: Role) -> Answer<Share> {
    let grantee = match grantee {
        Grantee::User(id) => wit::Grantee::User(id.clone()),
        Grantee::Group(id) => wit::Grantee::Group(id.clone()),
        Grantee::Everyone => {
            return Err(super::Fault::new(
                crate::host::FaultKind::Invalid,
                NOT_EVERYONE,
            ));
        }
    };
    Ok(share(wit::grant(id, &grantee, role_out(role))?))
}

pub(crate) fn collection_revoke(id: &str, share: &str) -> Answer<()> {
    Ok(wit::revoke(id, share)?)
}

pub(crate) fn collection_leave(id: &str) -> Answer<()> {
    Ok(wit::leave(id)?)
}
