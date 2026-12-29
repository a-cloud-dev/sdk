use super::Answer;
use super::bindings::acloud::platform::authorization as wit;
use crate::sharing::{Grantee, Held, PersonActions, Resource, Share};

fn grantee_out(to: &Grantee) -> wit::Grantee {
    match to {
        Grantee::User(id) => wit::Grantee::User(id.clone()),
        Grantee::Group(id) => wit::Grantee::Group(id.clone()),
        Grantee::Everyone => wit::Grantee::Everyone,
    }
}

pub(super) fn share_in(found: wit::ShareEntry) -> Share {
    Share {
        id: found.id,
        grantee: match found.grantee {
            wit::Grantee::User(id) => Grantee::User(id),
            wit::Grantee::Group(id) => Grantee::Group(id),
            wit::Grantee::Everyone => Grantee::Everyone,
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

pub(crate) fn my_actions(resource: &Resource) -> Answer<Vec<String>> {
    let target = wit::ResourceRef {
        owner: resource.owner().to_owned(),
        kind: resource.kind().to_owned(),
        id: resource.id().to_owned(),
    };
    Ok(wit::my_actions(&target)?)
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

pub(crate) fn register_shared(kind: &str, id: &str, members: &[(Grantee, &[&str])]) -> Answer<()> {
    let members: Vec<wit::Member> = members
        .iter()
        .map(|(to, actions)| wit::Member {
            grantee: grantee_out(to),
            actions: actions.iter().map(|&action| action.to_owned()).collect(),
        })
        .collect();
    Ok(wit::register_shared(kind, id, &members)?)
}

pub(crate) fn accessible(
    kind: &str,
    action: &str,
    after: Option<&str>,
    limit: u32,
) -> Answer<(Vec<Held>, Option<String>)> {
    let found = wit::accessible(kind, action, after, limit)?;
    let held = found.resources.into_iter().map(|held| Held {
        id: held.id,
        actions: held.actions,
    });
    Ok((held.collect(), found.next))
}

pub(crate) fn allowed(
    kind: &str,
    id: &str,
    action: &str,
    people: &[String],
) -> Answer<Vec<String>> {
    Ok(wit::allowed(kind, id, action, people)?)
}

pub(crate) fn people_on(
    thing: &Resource,
    action: Option<&str>,
    after: Option<&str>,
    limit: u32,
) -> Answer<(Vec<PersonActions>, Option<String>)> {
    let found = wit::people(thing.kind(), thing.id(), action, after, limit)?;
    let people = found.people.into_iter().map(|one| PersonActions {
        person: one.person,
        actions: one.actions,
    });
    Ok((people.collect(), found.next))
}
