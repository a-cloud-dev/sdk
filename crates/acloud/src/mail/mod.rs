//! The mail of the person in this request. Only a person's request can reach it,
//! no job and no event handler. Changes take effect at once, also when the
//! request fails later.

mod delivery;
mod send;
mod types;

use std::panic::Location;

use crate::blobs::Blob;
use crate::error::at;
use crate::{Result, db, host};

pub use delivery::{
    Action, Rule, RuleField, Vacation, rules, set_rules, set_signature, set_vacation, signature,
    vacation,
};
#[doc(hidden)]
pub use send::{Attachment, Content};
pub use send::{
    Delivery, Draft, Identity, Sending, State, Submission, cancel, identities, submissions,
};
pub use types::{
    Address, Change, Changes, Drawing, Header, Mailbox, Marks, Message, Part, Purpose, Query,
    Selection, Thread, ThreadPage,
};

fn writing(location: &Location<'_>) -> Result<()> {
    db::changing(location)
}

#[track_caller]
pub fn mailboxes() -> Result<Vec<Mailbox>> {
    at(host::mail_mailboxes(), Location::caller())
}

/// The mailbox of a purpose, such as the inbox.
#[track_caller]
pub fn mailbox(purpose: Purpose) -> Result<Mailbox> {
    let mut found = mailboxes()?.into_iter();
    found
        .find(|mailbox| mailbox.purpose == purpose)
        .ok_or_else(crate::Error::not_found)
}

#[track_caller]
pub fn create_mailbox(name: &str) -> Result<Mailbox> {
    let location = Location::caller();
    writing(location)?;
    at(host::mail_create_mailbox(name), location)
}

#[track_caller]
pub fn rename_mailbox(id: &str, name: &str) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::mail_rename_mailbox(id, name), location)
}

#[track_caller]
pub fn delete_mailbox(id: &str) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::mail_delete_mailbox(id), location)
}

#[track_caller]
pub fn labels() -> Result<Vec<String>> {
    at(host::mail_labels(), Location::caller())
}

/// Conversations, the newest first, at most 100.
#[track_caller]
pub fn threads(query: &Query, after: Option<&str>, limit: u32) -> Result<ThreadPage> {
    at(host::mail_threads(query, after, limit), Location::caller())
}

/// The headers of up to 50 conversations.
#[track_caller]
pub fn headers(threads: &[String]) -> Result<Vec<Header>> {
    at(host::mail_headers(threads), Location::caller())
}

/// Up to 20 messages with their text.
#[track_caller]
pub fn messages(ids: &[String]) -> Result<Vec<Message>> {
    at(host::mail_messages(ids), Location::caller())
}

#[track_caller]
pub fn attachment(message: &str, index: u32) -> Result<Blob> {
    at(host::mail_open_part(message, index), Location::caller())
}

/// The message as the cloud draws it.
#[track_caller]
pub fn display(message: &str) -> Result<Drawing> {
    at(host::mail_display(message), Location::caller())
}

/// The whole message as it arrived.
#[track_caller]
pub fn source(message: &str) -> Result<Blob> {
    at(host::mail_source(message), Location::caller())
}

/// Up to 20 people the person wrote to or heard from.
#[track_caller]
pub fn recent_people(text: &str, limit: u32) -> Result<Vec<Address>> {
    at(host::mail_recent_people(text, limit), Location::caller())
}

/// What changed since `token`. Without one, only the token to start from.
#[track_caller]
pub fn changes(token: Option<&str>, limit: u32) -> Result<Changes> {
    at(host::mail_changes_since(token, limit), Location::caller())
}

#[track_caller]
pub fn mark(wanted: &Selection, marks: &Marks) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::mail_mark(wanted, marks), location)
}

#[track_caller]
pub fn move_to(wanted: &Selection, mailbox: &str) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::mail_move(wanted, mailbox), location)
}

/// Moves to the trash. What is there already is gone for good.
#[track_caller]
pub fn remove(wanted: &Selection) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::mail_remove(wanted), location)
}
