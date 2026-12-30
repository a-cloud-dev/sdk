//! Files and folders of Files that a person gave to the plugin, with that
//! person's rights. A page asks for them with `FilePicker`; a given folder
//! holds for what is inside it.
//!
//! Writing needs a folder or file given for changes, happens outside
//! transactions, and never from a job or an event handler.

mod reading;

use std::panic::Location;

use serde::Serialize;

#[doc(hidden)]
pub use reading::Readers;
pub use reading::{
    Changes, Part, Reader, Reading, ReadingState, changes, mine, open_for, picture, readers,
    reading, still,
};

use crate::blobs::Blob;
use crate::events::{Delivery, Heard};
use crate::{Error, Result, Subject, Timestamp, db, error::at, host};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum EntryKind {
    File,
    Folder,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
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
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Listing {
    pub entries: Vec<Entry>,
    pub next: Option<String>,
}

/// What a file event is about.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Node {
    File(String),
    Folder(String),
}

impl Node {
    pub fn id(&self) -> &str {
        match self {
            Self::File(id) | Self::Folder(id) => id,
        }
    }
}

impl Heard for Node {
    fn heard(delivery: Delivery) -> Result<Self> {
        let Subject { kind, id } = delivery.subject;
        match kind.as_str() {
            "file" => Ok(Self::File(id)),
            "folder" => Ok(Self::Folder(id)),
            _ => Err(Error::internal(format_args!(
                "{} is not about a file or folder",
                delivery.name
            ))),
        }
    }
}

/// A folder a person gave to the plugin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct FolderGrant {
    pub folder: Entry,
    /// The id of who gave it.
    pub person: String,
    pub since: Timestamp,
}

#[doc(hidden)]
#[derive(serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    Version,
    Running,
}

#[doc(hidden)]
#[derive(serde::Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Grants {
    pub grants: Vec<FolderGrant>,
    pub next: Option<String>,
}

const PAGE: u32 = 200;

impl Entry {
    pub fn is_folder(&self) -> bool {
        self.kind == EntryKind::Folder
    }

    #[track_caller]
    pub fn open(&self) -> Result<Blob> {
        open(&self.id)
    }

    /// New content as a version of its own, if nobody changed the file since
    /// this entry was read.
    #[track_caller]
    pub fn replace(&self, content: &Blob) -> Result<Entry> {
        replace(&self.id, content, &self.version)
    }

    /// Like [`set_preview`], for the content this entry was read with.
    #[track_caller]
    pub fn set_preview(&self, picture: &Blob) -> Result<()> {
        set_preview(&self.id, picture, &self.version)
    }

    /// Like [`autosave`].
    #[track_caller]
    pub fn autosave(&self, content: &Blob) -> Result<Entry> {
        autosave(&self.id, content, &self.version)
    }

    /// Like [`replace_end`].
    #[track_caller]
    pub fn replace_end(&self, kept: u64, end: &Blob) -> Result<Entry> {
        save_end(&self.id, (kept, end), &self.version, Keep::Version)
    }

    /// Like [`autosave_end`].
    #[track_caller]
    pub fn autosave_end(&self, kept: u64, end: &Blob) -> Result<Entry> {
        save_end(&self.id, (kept, end), &self.version, Keep::Running)
    }
}

/// Everything in a folder, or everything given with `None`.
#[track_caller]
pub fn all(folder: Option<&str>) -> Result<Vec<Entry>> {
    let mut entries = Vec::new();
    let mut after = None;
    loop {
        let page = children(folder, after.as_deref(), PAGE)?;
        entries.extend(page.entries);
        after = page.next;
        if after.is_none() {
            return Ok(entries);
        }
    }
}

/// The folders given to the plugin, with who gave each.
#[track_caller]
pub fn granted() -> Result<Vec<FolderGrant>> {
    let location = Location::caller();
    let mut grants = Vec::new();
    let mut after = None;
    loop {
        let page = at(host::file_granted(after.as_deref(), PAGE), location)?;
        grants.extend(page.grants);
        after = page.next;
        if after.is_none() {
            return Ok(grants);
        }
    }
}

#[track_caller]
pub fn get(id: &str) -> Result<Entry> {
    at(host::file_get(id), Location::caller())
}

/// One part of what is in a folder, sorted by name, or of everything given with
/// `None`. A part holds 200 at most.
#[track_caller]
pub fn children(folder: Option<&str>, after: Option<&str>, limit: u32) -> Result<Listing> {
    let found = host::file_children(folder, after, limit);
    at(found, Location::caller())
}

/// The content of a file, up to 256 MiB. One request opens 64 files at most.
#[track_caller]
pub fn open(id: &str) -> Result<Blob> {
    at(host::file_open(id), Location::caller())
}

/// A new file in a folder given for changes. Fails with status 409 if the
/// name is taken.
#[track_caller]
pub fn create(folder: &str, name: &str, content: &Blob) -> Result<Entry> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::file_create(folder, name, &content.id), location)
}

/// New content for a file, kept as a version that nothing overwrites later.
/// Fails with status 409 if it was changed since `version` was read.
#[track_caller]
pub fn replace(id: &str, content: &Blob, version: &str) -> Result<Entry> {
    save(id, content, version, Keep::Version)
}

/// Like [`replace`], for what an editor saves while a person types: it
/// replaces the running version of the same person, until 15 minutes pass
/// without a save.
#[track_caller]
pub fn autosave(id: &str, content: &Blob, version: &str) -> Result<Entry> {
    save(id, content, version, Keep::Running)
}

/// Like [`replace`], when only the end of a file changed: its first `kept` bytes
/// stay and `end` follows them, so the start is not sent again. Fails with
/// status 422 if the file is shorter than `kept`.
#[track_caller]
pub fn replace_end(id: &str, kept: u64, end: &Blob, version: &str) -> Result<Entry> {
    save_end(id, (kept, end), version, Keep::Version)
}

/// Like [`autosave`], with the end only, see [`replace_end`].
#[track_caller]
pub fn autosave_end(id: &str, kept: u64, end: &Blob, version: &str) -> Result<Entry> {
    save_end(id, (kept, end), version, Keep::Running)
}

/// The picture Files shows of a file given for changes, until the file
/// changes: a PNG or JPEG of 1 MiB and 4096 x 4096 points at most, drawn from
/// `version`. Where the cloud draws its own (images, PDF, text), that one stays.
#[track_caller]
pub fn set_preview(id: &str, picture: &Blob, version: &str) -> Result<()> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::file_set_preview(id, &picture.id, version), location)
}

#[track_caller]
fn save(id: &str, content: &Blob, version: &str, keep: Keep) -> Result<Entry> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::file_replace(id, &content.id, version, keep), location)
}

#[track_caller]
fn save_end(id: &str, (kept, end): (u64, &Blob), version: &str, keep: Keep) -> Result<Entry> {
    let location = Location::caller();
    db::changing(location)?;
    let saved = host::file_replace_end(id, (kept, &end.id), (version, keep));
    at(saved, location)
}
