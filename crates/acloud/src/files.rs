//! The files of the person who asks, with that person's rights.

use std::panic::Location;

use serde::Serialize;

use crate::blobs::Blob;
use crate::{Result, Timestamp, db, error::at, host};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum EntryKind {
    File,
    Folder,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub id: String,
    pub kind: EntryKind,
    pub name: String,
    pub media_type: String,
    pub size: u64,
    /// Changes with every change of the content.
    pub version: String,
    pub changed_at: Timestamp,
    pub writable: bool,
}

/// One part of a folder, with where to continue.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Listing {
    pub entries: Vec<Entry>,
    pub next: Option<String>,
}

#[track_caller]
pub fn get(id: &str) -> Result<Entry> {
    at(host::file_get(id), Location::caller())
}

/// What is in a folder, or in the home folder with `None`.
#[track_caller]
pub fn children(folder: Option<&str>, after: Option<&str>, limit: u32) -> Result<Listing> {
    let found = host::file_children(folder, after, limit);
    at(found, Location::caller())
}

/// The content of a file.
#[track_caller]
pub fn open(id: &str) -> Result<Blob> {
    at(host::file_open(id), Location::caller())
}

#[track_caller]
pub fn create(folder: Option<&str>, name: &str, content: &Blob) -> Result<Entry> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::file_create(folder, name, &content.id), location)
}

/// New content for a file. Fails with status 409 if it was changed since
/// `version` was read.
#[track_caller]
pub fn replace(id: &str, content: &Blob, version: &str) -> Result<Entry> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::file_replace(id, &content.id, version), location)
}
