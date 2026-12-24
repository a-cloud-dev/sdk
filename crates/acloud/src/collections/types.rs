use serde::{Deserialize, Serialize};

use crate::sharing::Grantee;
use crate::{Subject, Timestamp};

/// What a collection holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum Kind {
    /// Events and tasks as iCalendar text.
    Calendar,
    /// People as vCard text.
    AddressBook,
}

/// What the person may do with a collection, from least to most.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum Role {
    /// Sees only when an event takes place.
    Busy,
    View,
    Edit,
    Manage,
    Owner,
}

impl Role {
    /// Whether objects can be added, changed and removed.
    pub fn can_write(self) -> bool {
        self >= Self::Edit
    }
}

/// A calendar or an address book the person can see.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Collection {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    pub description: String,
    pub color: String,
    pub timezone: String,
    pub components: Vec<String>,
    pub role: Role,
    pub owner: String,
    pub owner_name: String,
    pub is_default: bool,
    /// Changes with every change inside. See [`changes`](super::changes).
    pub token: String,
}

/// What a person sets about a collection. The name is needed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Details {
    pub name: String,
    pub description: String,
    pub color: String,
    pub timezone: String,
}

/// One object: its collection and the `UID` written in its text.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Key {
    pub collection: String,
    pub uid: String,
}

impl Key {
    pub fn new(collection: impl Into<String>, uid: impl Into<String>) -> Self {
        Self {
            collection: collection.into(),
            uid: uid.into(),
        }
    }
}

/// One version of an object, as a change states it. A plugin that keeps `key` and
/// `etag` in its own tables changes the object without reading it again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Version {
    pub key: Key,
    pub etag: String,
}

impl Version {
    pub fn new(key: Key, etag: impl Into<String>) -> Self {
        Self {
            key,
            etag: etag.into(),
        }
    }
}

impl From<&Object> for Version {
    fn from(object: &Object) -> Self {
        Self::new(object.key.clone(), &object.etag)
    }
}

/// An event, task or contact with its text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Object {
    pub key: Key,
    /// Names this version. A change states it, and fails if another one came first.
    pub etag: String,
    /// `VEVENT`, `VTODO`, `VCARD` and so on.
    pub component: String,
    /// iCalendar or vCard text. Empty if it is too large to hand out.
    pub data: String,
    /// Details are hidden from this person: only the times are left.
    pub masked: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct ObjectPage {
    pub items: Vec<Object>,
    /// Pass it as `after` for the following page.
    pub next: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Fetched {
    pub items: Vec<Object>,
    /// Did not fit. Ask for them again.
    pub rest: Vec<Key>,
}

/// Narrows a list of entries.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filter {
    /// Part of the title, at most 100 bytes.
    pub text: Option<String>,
    pub category: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Entry {
    pub key: Key,
    pub etag: String,
    pub title: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Entries {
    /// Ordered by title.
    pub items: Vec<Entry>,
    /// How many there are over all pages.
    pub total: u32,
    pub next: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Category {
    pub name: String,
    pub count: u32,
}

/// One time an object takes place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Occurrence {
    pub key: Key,
    pub start: Timestamp,
    pub end: Timestamp,
}

/// What takes place in a span of time.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Span {
    pub objects: Vec<Object>,
    /// Repeating events appear once for each time.
    pub occurrences: Vec<Occurrence>,
    /// Repeat more often than was worked out.
    pub truncated: Vec<Key>,
    pub next: Option<String>,
}

/// What changed in a collection since a token.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Delta {
    pub changed: Vec<Object>,
    /// The `UID`s that are gone.
    pub removed: Vec<String>,
    /// Ask with it next time.
    pub token: String,
    /// Ask again right away.
    pub more: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum Operation {
    Put {
        key: Key,
        data: String,
        etag: Option<String>,
    },
    Remove {
        key: Key,
        etag: String,
    },
    Move {
        key: Key,
        etag: String,
        target: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Written {
    pub key: Key,
    /// The new version, or nothing for a removed object.
    pub etag: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Applied {
    pub items: Vec<Written>,
    /// Guests who could not be told.
    pub not_notified: Vec<String>,
}

#[derive(serde::Serialize, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Share {
    pub id: String,
    pub grantee: Grantee,
    pub name: String,
    pub role: Role,
}

/// A reminder of an event is due for a person.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Alarm {
    pub id: String,
    pub person: String,
    pub key: Key,
    pub title: String,
    pub start: Timestamp,
    /// For a notification about the event.
    pub about: Subject,
}

impl Alarm {
    #[doc(hidden)]
    pub fn handed(
        id: String,
        person: String,
        key: Key,
        title: String,
        start: Timestamp,
        about: Subject,
    ) -> Self {
        Self {
            id,
            person,
            key,
            title,
            start,
            about,
        }
    }
}
