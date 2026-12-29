use std::panic::Location;

use serde::Serialize;

use crate::{Error, Result, host};

const LOOKUP_LIMIT: usize = 100;

/// Who is calling. It is checked by the server and cannot be chosen by a client.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Actor {
    pub id: String,
    /// The name the person signs in with, `anna`. A service and a visitor have
    /// none.
    pub account: Option<String>,
    pub name: String,
    pub language: Option<String>,
    pub time_zone: Option<String>,
    pub is_service: bool,
    /// A visitor without an account, on a public address.
    pub is_anonymous: bool,
}

/// Someone the caller may see.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Person {
    pub id: String,
    pub name: String,
}

/// Whether somebody still is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum Standing {
    Active,
    /// Disabled, or deleted and still in the time of grace: they can come back.
    Away,
    /// Deleted for good. What was theirs can go.
    Gone,
    /// Nobody with this id has anything in the plugin, or there never was such a person.
    /// Never take it for gone.
    Unknown,
}

/// The user of this request.
#[track_caller]
pub fn me() -> Result<Actor> {
    let location = Location::caller();
    host::actor().map_err(|fault| Error::from_fault(fault, location))
}

/// The plugin whose call is being answered, by its name. None when a person
/// or the server calls: a page, a route, a job or an event. The server says it,
/// the caller cannot choose it.
#[track_caller]
pub fn caller() -> Result<Option<String>> {
    let location = Location::caller();
    host::caller().map_err(|fault| Error::from_fault(fault, location))
}

/// Names of people by their ids. Ids the caller may not see are left out.
#[track_caller]
pub fn people(ids: &[String]) -> Result<Vec<Person>> {
    let location = Location::caller();
    let mut found = Vec::with_capacity(ids.len());
    for chunk in ids.chunks(LOOKUP_LIMIT) {
        found.extend(host::people(chunk).map_err(|fault| Error::from_fault(fault, location))?);
    }
    Ok(found)
}

/// Whether these people still are there, in the same order. Only a job and an event
/// handler may ask.
#[track_caller]
pub fn standing_of(people: &[&str]) -> Result<Vec<Standing>> {
    let location = Location::caller();
    let mut found = Vec::with_capacity(people.len());
    for chunk in people.chunks(LOOKUP_LIMIT) {
        let chunk: Vec<String> = chunk.iter().map(|id| (*id).to_owned()).collect();
        found
            .extend(host::standing_of(&chunk).map_err(|fault| Error::from_fault(fault, location))?);
    }
    Ok(found)
}
