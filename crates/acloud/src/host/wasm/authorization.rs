use super::bindings::acloud::platform::authorization as wit;
use super::{Answer, faults};
use crate::sharing::{Grantee, Resource, Share};

use super::{Fault, FaultKind};

faults!(wit::Error);

fn grantee_out(to: &Grantee) -> wit::Grantee {
    match to {
        Grantee::User(id) => wit::Grantee::User(id.clone()),
        Grantee::Group(id) => wit::Grantee::Group(id.clone()),
    }
}

fn share_in(found: wit::ShareEntry) -> Share {
    Share {
        id: found.id,
        grantee: match found.grantee {
            wit::Grantee::User(id) => Grantee::User(id),
            wit::Grantee::Group(id) => Grantee::Group(id),
        },
        actions: found.actions,
    }
}

pub(crate) fn register(kind: &str, id: &str) -> Answer<()> {
    Ok(wit::register(kind, id)?)
}

pub(crate) fn unregister(kind: &str, id: &str) -> Answer<()> {
    Ok(wit::unregister(kind, id)?)
}

pub(crate) fn transfer(kind: &str, id: &str, owner: &str) -> Answer<()> {
    Ok(wit::transfer(kind, id, owner)?)
}

pub(crate) fn check(resource: &Resource, action: &str) -> Answer<bool> {
    let target = wit::ResourceRef {
        owner: resource.owner().to_owned(),
        kind: resource.kind().to_owned(),
        id: resource.id().to_owned(),
    };
    Ok(wit::check(&target, action)?)
}

pub(crate) fn grant(resource: &Resource, to: &Grantee, actions: &[&str]) -> Answer<Share> {
    let actions: Vec<String> = actions.iter().map(|&action| action.to_owned()).collect();
    let found = wit::grant(resource.kind(), resource.id(), &grantee_out(to), &actions)?;
    Ok(share_in(found))
}

pub(crate) fn grants(resource: &Resource) -> Answer<Vec<Share>> {
    let found = wit::grants(resource.kind(), resource.id())?;
    Ok(found.into_iter().map(share_in).collect())
}

pub(crate) fn revoke(share: i64) -> Answer<()> {
    Ok(wit::revoke(share)?)
}
