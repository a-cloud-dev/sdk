//! Makes things of the plugin findable.
//!
//! Who may see `about` may find the entry: a kind with `#[acloud::resource]`.
//! Another kind is an error. After a lost
//! index the server reads everything again through the function marked
//! [`search_source`](macro@crate::search_source).

mod newest;

use std::panic::Location;

use serde::Serialize;

use crate::{Result, Subject, Timestamp, db, error::at, host};

pub use newest::{Found, Hits, Newest, newest};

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

/// An entry that was found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Hit {
    pub id: String,
    pub about: Vec<Subject>,
    pub title: String,
    /// A piece of the text around what was searched.
    pub snippet: String,
    pub path: String,
    pub changed_at: Timestamp,
}

/// The plugin's own entries the person who asks may see, the best first, by
/// words and by the start of words in titles. At most 50, none for an empty
/// query. With `about`, only entries about that thing. Entries put by the same
/// request are found once it is saved. [`newest`] goes through all of them.
///
/// `-word` leaves out what has the word in its title or text, and `"two words"`
/// finds them only side by side.
#[track_caller]
pub fn find(query: &str, about: Option<&Subject>, limit: u32) -> Result<Vec<Hit>> {
    at(host::search_find(query, about, limit), Location::caller())
}

/// Entries told apart by a query. See [`sift`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Sifted {
    pub matching: Vec<String>,
    pub not_matching: Vec<String>,
}

/// Tells of the plugin's own entries with these ids which match a query, as
/// [`find`] matches, and which do not. For a list the plugin makes itself and
/// narrows by words.
///
/// An id in neither list is not known: there is no such entry, the server has
/// not taken in its last change yet, or the person who asks may not see it. To
/// leave out what has a word, or to delete the rest, act on `not_matching`,
/// never on what is missing in `matching`:
///
/// ```no_run
/// # fn delete(_: &[String]) -> acloud::Result<()> { Ok(()) }
/// # fn all_but_spring(ids: &[String]) -> acloud::Result<()> {
/// let found = acloud::search::sift("spring", ids)?;
/// delete(&found.not_matching)
/// # }
/// ```
///
/// More than 100 ids at once are refused, and so is a query without a word to
/// look for, such as `-spring` alone.
#[track_caller]
pub fn sift(query: &str, ids: &[String]) -> Result<Sifted> {
    at(host::search_sift(query, ids), Location::caller())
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
