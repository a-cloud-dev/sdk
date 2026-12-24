use serde::{Deserialize, Serialize};

use crate::Timestamp;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Address {
    pub name: String,
    pub address: String,
}

impl Address {
    pub fn new(address: impl Into<String>) -> Self {
        Self {
            name: String::new(),
            address: address.into(),
        }
    }

    pub fn named(name: impl Into<String>, address: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            address: address.into(),
        }
    }
}

/// What a mailbox is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum Purpose {
    Inbox,
    Drafts,
    Sent,
    Archive,
    Junk,
    Trash,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Mailbox {
    pub id: String,
    pub name: String,
    pub purpose: Purpose,
    pub total: u64,
    pub unread: u64,
}

/// Which conversations to list. What is left out does not narrow the list.
#[derive(serde::Serialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    pub mailbox: Option<String>,
    /// In subject, sender and recipients, up to 200 bytes.
    pub text: String,
    pub label: String,
    pub unread: bool,
    pub starred: bool,
}

impl Query {
    pub fn in_mailbox(mailbox: impl Into<String>) -> Self {
        Self {
            mailbox: Some(mailbox.into()),
            ..Self::default()
        }
    }
}

/// A conversation as a list shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Thread {
    pub id: String,
    pub mailbox: String,
    /// The newest message in it.
    pub message: String,
    pub subject: String,
    pub sender: String,
    pub sender_address: String,
    pub recipients: String,
    pub preview: String,
    pub labels: Vec<String>,
    pub messages: u64,
    pub unread: u64,
    pub starred: bool,
    pub has_attachments: bool,
    pub draft: bool,
    pub at: Timestamp,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct ThreadPage {
    pub items: Vec<Thread>,
    pub next: Option<String>,
}

/// What is known of a message without reading it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Header {
    pub id: String,
    pub thread: String,
    pub mailboxes: Vec<String>,
    pub subject: String,
    pub sender: String,
    pub sender_address: String,
    pub recipients: String,
    pub copies: String,
    pub labels: Vec<String>,
    pub read: bool,
    pub starred: bool,
    pub draft: bool,
    pub answered: bool,
    pub preview: String,
    pub has_attachments: bool,
    pub size: u64,
    pub at: Timestamp,
}

/// An attachment. Open it with [`attachment`](super::attachment).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Part {
    pub index: u32,
    pub name: String,
    pub media_type: String,
    pub size: u64,
    pub content_id: Option<String>,
    pub inline: bool,
}

/// A message with its text. A page shows it as it was written with
/// `<MailBody message={id}>`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Message {
    pub header: Header,
    pub message_id: Option<String>,
    pub author: Option<Address>,
    pub reply_to: Vec<Address>,
    pub recipients: Vec<Address>,
    pub copies: Vec<Address>,
    pub blind_copies: Vec<Address>,
    pub text: String,
    pub parts: Vec<Part>,
    /// Part of the text was left out, see [`source`](super::source).
    pub truncated: bool,
}

/// A message ready to be drawn, without anything a stranger could run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Drawing {
    pub message: String,
    /// The blocks to draw, as JSON.
    pub blocks: String,
    /// Pictures on other servers, which are not loaded before the person agrees.
    pub remote_pictures: u32,
    /// Part of the text was left out, see [`source`](super::source).
    pub cut: bool,
}

/// Whole conversations or single messages.
#[derive(serde::Serialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub threads: Vec<String>,
    pub messages: Vec<String>,
    /// Only what of the conversations is in this mailbox.
    pub mailbox: Option<String>,
}

impl Selection {
    pub fn thread(id: impl Into<String>) -> Self {
        Self {
            threads: vec![id.into()],
            ..Self::default()
        }
    }

    pub fn message(id: impl Into<String>) -> Self {
        Self {
            messages: vec![id.into()],
            ..Self::default()
        }
    }
}

/// What to change about messages. What is left out stays.
#[derive(serde::Serialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub read: Option<bool>,
    pub starred: Option<bool>,
    pub add_labels: Vec<String>,
    pub remove_labels: Vec<String>,
}

impl Marks {
    pub fn read() -> Self {
        Self {
            read: Some(true),
            ..Self::default()
        }
    }

    pub fn unread() -> Self {
        Self {
            read: Some(false),
            ..Self::default()
        }
    }

    pub fn starred(starred: bool) -> Self {
        Self {
            starred: Some(starred),
            ..Self::default()
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Change {
    pub thread: String,
    pub mailbox: String,
    pub gone: bool,
}

/// What changed since a token.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Changes {
    /// Ask from here next time.
    pub token: String,
    pub threads: Vec<Change>,
    pub mailboxes: bool,
    pub more: bool,
}
