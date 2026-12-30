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

/// The job title and the department of a person. Both can be empty.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Position {
    pub title: String,
    pub department: String,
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

/// What these people do and in which department, in the same order. `None` for ids
/// nobody has and for people the one who asks may not see. A job and an event handler
/// have no person: they read the people of groups that something of this plugin is
/// shared with. To change them there is [`profiles`](crate::profiles).
#[track_caller]
pub fn positions(people: &[&str]) -> Result<Vec<Option<Position>>> {
    in_chunks(people, host::positions, Location::caller())
}

/// The time zones these people keep, such as `Europe/Berlin`, in the same order, to
/// say what day it is for them. `None` for who keeps none yet, for ids nobody has and
/// for people the one who asks may not see. A job and an event handler have no person:
/// they get the zones of people who own or were given something of this plugin.
#[track_caller]
pub fn time_zones(people: &[&str]) -> Result<Vec<Option<String>>> {
    in_chunks(people, host::time_zones, Location::caller())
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

/// The people in a group, in pages in the order of their ids: up to `limit`, at
/// most 200, after the person with the id `after`. A page shorter than you asked
/// for is the last one.
///
/// ```no_run
/// # fn tell(_: &[String]) -> acloud::Result<()> { Ok(()) }
/// # fn all(group: &str) -> acloud::Result<()> {
/// let mut after: Option<String> = None;
/// loop {
///     let page = acloud::directory::members(group, after.as_deref(), 200)?;
///     let ids: Vec<String> = page.into_iter().map(|person| person.id).collect();
///     tell(&ids)?;
///     if ids.len() < 200 {
///         return Ok(());
///     }
///     after = ids.last().cloned();
/// }
/// # }
/// ```
///
/// Whoever left the group is missing at once. If you keep the people of a group
/// yourself, listen to [`GROUP_CHANGED`](crate::events::platform::GROUP_CHANGED)
/// and read them again.
///
/// A person reads the groups they are in, an administrator reads all of them.
/// Everybody else gets `Denied`, also for a group that does not exist, although
/// [`find`] gives its name. A job and an event handler have no person: they read
/// the groups that something of this plugin is shared with. Use such a list to
/// tell people something, and do not show it to others.
#[track_caller]
pub fn members(group: &str, after: Option<&str>, limit: u32) -> Result<Vec<Party>> {
    at(host::members(group, after, limit), Location::caller())
}

pub(crate) fn in_chunks<T, Ask>(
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
