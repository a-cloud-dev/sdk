//! Invitations and free times.

use std::panic::Location;

use serde::{Deserialize, Serialize};

use super::{Applied, Key};
use crate::error::at;
use crate::{Result, Timestamp, db, host};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rsvp {
    Accepted,
    Tentative,
    Declined,
}

/// An invitation the person has not answered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Invitation {
    pub key: Key,
    pub title: String,
    pub start: Timestamp,
    pub organizer: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Busy {
    pub start: Timestamp,
    pub end: Timestamp,
    pub tentative: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct FreeBusy {
    pub person: String,
    pub name: String,
    /// `false` if the person does not show their times.
    pub visible: bool,
    pub spans: Vec<Busy>,
}

/// Answers an invitation and tells the organizer.
#[track_caller]
pub fn respond(key: &Key, answer: Rsvp) -> Result<Applied> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::respond(key, answer), location)
}

#[track_caller]
pub fn invitations(limit: u32) -> Result<Vec<Invitation>> {
    at(host::invitations(limit), Location::caller())
}

/// When these people are busy between two times.
#[track_caller]
pub fn free_busy(people: &[&str], start: Timestamp, end: Timestamp) -> Result<Vec<FreeBusy>> {
    at(host::free_busy(people, start, end), Location::caller())
}

/// How `ORGANIZER` and `ATTENDEE` name these people, in the same order. The ids
/// are those of the [`directory`](crate::directory), at most 200. Write the name
/// into `CN`, it is what phones show.
#[track_caller]
pub fn addresses(people: &[&str]) -> Result<Vec<String>> {
    at(host::addresses(people), Location::caller())
}

/// Every address that stands for the person who asks, also in older events. The
/// first one is what new events use.
#[track_caller]
pub fn my_addresses() -> Result<Vec<String>> {
    at(host::my_addresses(), Location::caller())
}
