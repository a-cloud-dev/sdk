//! Writing and sending mail, and how it arrives.

use std::panic::Location;

use serde::Serialize;

use super::{Address, writing};
use crate::blobs::Blob;
use crate::error::at;
use crate::{Result, Timestamp, host};

/// An address the person can send from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Identity {
    pub address: String,
    pub name: String,
    pub default: bool,
}

#[doc(hidden)]
#[derive(serde::Serialize, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum Content {
    Blob(String),
    /// An attachment of a message the person has.
    Part {
        message: String,
        index: u32,
    },
}

#[doc(hidden)]
#[derive(serde::Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Attachment {
    pub content: Content,
    pub content_id: Option<String>,
}

/// A message being written.
#[derive(serde::Serialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    /// One of the addresses of [`identities`].
    pub from: String,
    pub recipients: Vec<Address>,
    pub copies: Vec<Address>,
    pub blind_copies: Vec<Address>,
    pub subject: String,
    pub text: String,
    /// Formatted text as the JSON of a rich text document. The cloud makes the
    /// mail and its plain version from it.
    pub document: Option<String>,
    /// The id of the message quoted below the text.
    pub quotes: Option<String>,
    /// The id of the message this answers.
    pub in_reply_to: Option<String>,
    #[doc(hidden)]
    pub attachments: Vec<Attachment>,
}

impl Draft {
    pub fn from(address: impl Into<String>) -> Self {
        Self {
            from: address.into(),
            ..Self::default()
        }
    }

    pub fn to(mut self, address: impl Into<String>) -> Self {
        self.recipients.push(Address::new(address));
        self
    }

    pub fn copy_to(mut self, address: impl Into<String>) -> Self {
        self.copies.push(Address::new(address));
        self
    }

    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = subject.into();
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    /// What a rich text editor on the page holds.
    pub fn document(mut self, json: impl Into<String>) -> Self {
        self.document = Some(json.into());
        self
    }

    /// Quotes another message below the text.
    pub fn quoting(mut self, message: impl Into<String>) -> Self {
        self.quotes = Some(message.into());
        self
    }

    pub fn in_reply_to(mut self, message: impl Into<String>) -> Self {
        self.in_reply_to = Some(message.into());
        self
    }

    pub fn attach(mut self, content: &Blob) -> Self {
        self.attachments.push(Attachment {
            content: Content::Blob(content.id.clone()),
            content_id: None,
        });
        self
    }

    /// Takes over an attachment of another message.
    pub fn forward(mut self, message: impl Into<String>, index: u32) -> Self {
        self.attachments.push(Attachment {
            content: Content::Part {
                message: message.into(),
                index,
            },
            content_id: None,
        });
        self
    }

    /// Keeps it in the drafts and answers the id of the message. Saving again
    /// with the same `key` changes nothing. `replaces` is the draft it takes the
    /// place of.
    #[track_caller]
    pub fn save(&self, key: &str, replaces: Option<&str>) -> Result<String> {
        let location = Location::caller();
        writing(location)?;
        at(host::mail_save_draft(self, replaces, key), location)
    }

    /// Like [`send_with`](Self::send_with), at once.
    #[track_caller]
    pub fn send(&self, key: &str) -> Result<Submission> {
        self.send_with(&Sending::key(key))
    }

    /// Hands it over for delivery. Sending twice with the same key sends once
    /// and answers the same submission.
    #[track_caller]
    pub fn send_with(&self, options: &Sending) -> Result<Submission> {
        let location = Location::caller();
        writing(location)?;
        at(host::mail_send(self, options), location)
    }
}

/// How to send.
#[derive(serde::Serialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Sending {
    /// Names this one sending, 1 to 128 bytes.
    pub key: String,
    /// The draft that goes away with it.
    pub replaces: Option<String>,
    /// At most a year ahead.
    pub send_at: Option<Timestamp>,
    /// How long it can still be called back, up to 120 seconds.
    pub undo_seconds: u32,
}

impl Sending {
    pub fn key(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            ..Self::default()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum State {
    Waiting,
    Sending,
    Sent,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Delivery {
    pub address: String,
    pub status: String,
    pub detail: String,
}

/// A message handed over for delivery.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Submission {
    pub id: String,
    pub state: State,
    pub send_at: Timestamp,
    pub subject: String,
    pub recipients: Vec<Delivery>,
    pub error: String,
    pub draft: Option<String>,
}

#[track_caller]
pub fn identities() -> Result<Vec<Identity>> {
    at(host::mail_identities(), Location::caller())
}

/// Calls a waiting message back. Fails with status 409 once it is on its way.
#[track_caller]
pub fn cancel(submission: &str) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::mail_cancel(submission), location)
}

/// What became of up to 50 submissions.
#[track_caller]
pub fn submissions(ids: &[String]) -> Result<Vec<Submission>> {
    at(host::mail_submissions(ids), Location::caller())
}
