//! All of a person's files of a kind, once they agreed. The manifest names the
//! kinds in `[[reads_all]]`, a page asks with `ReadingRequest`. What is read
//! this way is never changed. See `guide/reading.md`.

use std::panic::Location;

use serde::Serialize;

use super::{Entry, Listing};
use crate::blobs::Blob;
use crate::{Result, Timestamp, error::at, host};

const PAGE: u32 = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum ReadingState {
    NotAsked,
    Refused,
    Given,
    /// The administrator switched it off for everybody.
    SwitchedOff,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Reading {
    pub state: ReadingState,
    /// The kinds the person agreed to.
    pub kinds: Vec<String>,
    /// Whether files others share with them count too.
    pub with_shared: bool,
    pub since: Option<Timestamp>,
}

/// A person who agreed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Reader {
    pub person: String,
    pub kinds: Vec<String>,
    pub with_shared: bool,
    pub since: Timestamp,
}

#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Readers {
    pub readers: Vec<Reader>,
    pub next: Option<String>,
}

/// What happened to the files you may read since a cursor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Changes {
    /// New files and files with other content.
    pub changed: Vec<Entry>,
    /// Files you told of before and may not read any more. Delete what you kept.
    pub gone: Vec<String>,
    /// Keep it and pass it the next time.
    pub cursor: String,
    /// Whether to call again now.
    pub more: bool,
    /// The cursor was too old: forget what you know and take `changed` as the
    /// beginning.
    pub anew: bool,
}

/// Which part of the files of a kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Part<'a> {
    pub kind: &'a str,
    pub after: Option<&'a str>,
    pub limit: u32,
    pub newest_first: bool,
}

impl<'a> Part<'a> {
    /// The first 500, oldest first.
    pub fn of(kind: &'a str) -> Self {
        Self {
            kind,
            after: None,
            limit: PAGE,
            newest_first: false,
        }
    }
}

/// Whether a person let you read their files. A request of a person leaves
/// `person` empty, a job or the running part names them.
#[track_caller]
pub fn reading(person: Option<&str>) -> Result<Reading> {
    at(host::file_reading(person), Location::caller())
}

/// Everybody who agreed. Only for jobs, events and the running part.
#[track_caller]
pub fn readers() -> Result<Vec<Reader>> {
    let location = Location::caller();
    let mut readers = Vec::new();
    let mut after = None;
    loop {
        let page = at(host::file_readers(after.as_deref(), PAGE), location)?;
        readers.extend(page.readers);
        after = page.next;
        if after.is_none() {
            return Ok(readers);
        }
    }
}

/// A part of a person's files of a kind.
#[track_caller]
pub fn mine(person: Option<&str>, part: Part<'_>) -> Result<Listing> {
    at(host::file_mine(person, part), Location::caller())
}

/// The content of a file a person agreed to let you read, for jobs and the
/// running part. In a person's own request [`open`](super::open) does it.
#[track_caller]
pub fn open_for(person: &str, id: &str) -> Result<Blob> {
    at(host::file_open_for(person, id), Location::caller())
}

/// The small picture of a picture file, longest side 1024, as WebP.
#[track_caller]
pub fn picture(person: Option<&str>, id: &str) -> Result<Vec<u8>> {
    at(host::file_picture(person, id), Location::caller())
}

/// Which of up to 500 files you may still read for this person. Ask before you
/// show what you kept about them. Inside an agent's call only the files in the
/// agent's folders are answered.
#[track_caller]
pub fn still(person: Option<&str>, ids: &[String]) -> Result<Vec<String>> {
    at(host::file_still(person, ids), Location::caller())
}

/// What changed since `cursor`, or everything from the start with `None`.
/// Not inside a transaction.
#[track_caller]
pub fn changes(person: Option<&str>, cursor: Option<&str>, limit: u32) -> Result<Changes> {
    at(
        host::file_changes(person, cursor, limit),
        Location::caller(),
    )
}
