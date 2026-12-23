//! Makes things of the plugin findable.
//!
//! Who may see `about` may find the entry: a kind with `#[acloud::resource]`, a
//! calendar or an address book. After a lost index the server reads
//! everything again through the function marked
//! [`search_source`](macro@crate::search_source).

use std::panic::Location;

use serde::Serialize;

use crate::{Result, Subject, Timestamp, db, error::at, host};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub id: String,
    /// Only who may see every one of these finds the entry. At least one.
    pub about: Vec<Subject>,
    pub title: String,
    pub text: String,
    /// The page of the plugin it opens.
    pub path: String,
    pub changed_at: Timestamp,
}

/// Some entries, with where to continue.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Batch {
    pub entries: Vec<Entry>,
    pub next: Option<String>,
}

/// Adds or replaces entries by their id.
#[track_caller]
pub fn put(entries: &[Entry]) -> Result<()> {
    let location = Location::caller();
    db::join(location)?;
    at(host::search_put(entries), location)
}

#[track_caller]
pub fn remove(ids: &[String]) -> Result<()> {
    let location = Location::caller();
    db::join(location)?;
    at(host::search_remove(ids), location)
}

#[doc(hidden)]
pub fn handle(
    after: Option<String>,
    limit: u32,
    source: fn(Option<String>, u32) -> Result<Batch>,
) -> Result<Batch, String> {
    crate::db::run(true, move || source(after, limit)).map_err(crate::handler::failed)
}
