//! Audio and video calls in the rooms of the person. The plugin asks who is in
//! a call and gets a ticket; the page joins with it.

use std::panic::Location;

use serde::Serialize;

use crate::error::at;
use crate::{Result, Timestamp, db, host};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Participant {
    pub person: String,
    pub device: String,
}

/// A call that is going on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Call {
    pub room: String,
    pub participants: Vec<Participant>,
}

/// Lets the page of the person join a call for a short time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Ticket {
    pub id: String,
    pub expires_at: Timestamp,
}

/// Whether calls work on this server.
#[track_caller]
pub fn available() -> Result<bool> {
    at(host::calls_available(), Location::caller())
}

/// The calls going on in some of these rooms, at most 200 rooms.
#[track_caller]
pub fn active(rooms: &[String]) -> Result<Vec<Call>> {
    at(host::calls_active(rooms), Location::caller())
}

#[track_caller]
pub fn join(room: &str) -> Result<Ticket> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::calls_join(room), location)
}

#[track_caller]
pub fn leave(room: &str) -> Result<()> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::calls_leave(room), location)
}
