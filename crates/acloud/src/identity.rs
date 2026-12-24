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

/// The user of this request.
#[track_caller]
pub fn me() -> Result<Actor> {
    let location = Location::caller();
    host::actor().map_err(|fault| Error::from_fault(fault, location))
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
