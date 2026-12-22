//! Tells other plugins that something happened, and hears it from them.
//!
//! An event says what it is about and never carries content. Who hears it asks
//! for the content with the rights of a person. Subscriptions are declared by
//! writing a handler in a module marked [`events`](macro@crate::events).

use std::panic::Location;

use serde::Serialize;

use crate::{Result, Subject, Timestamp, db, error::at, host};

/// What a handler receives. It can arrive twice, so a handler must cope.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Event {
    pub id: String,
    /// The plugin that published it.
    pub source: String,
    pub name: String,
    pub subject: Subject,
    pub at: Timestamp,
}

/// Publishes an event. It leaves when the changes of the request are saved, and
/// not at all if the request fails.
#[track_caller]
pub fn publish(name: &str, about: impl Into<Subject>) -> Result<()> {
    let location = Location::caller();
    db::join(location)?;
    at(host::publish(name, &about.into()), location)
}

#[doc(hidden)]
pub fn handle(event: Event, work: fn(Event) -> Result<()>) -> Result<(), String> {
    crate::handler::run(move || work(event))
}
