//! The conversations of the person in this request. Only a person's request can
//! reach them, no job and no event handler. What is written takes effect at
//! once, also when the request fails later. Rooms that are end-to-end encrypted
//! can be listed and not written to.

mod types;

use std::panic::Location;

use crate::blobs::Blob;
use crate::error::at;
use crate::{Result, db, host};

pub use types::{
    Changes, Content, Details, Entry, Mark, Member, MembershipChange, Message, NewRoom, Notify,
    Position, Reaction, Receipt, Role, Room, RoomPage, Settings, Timeline,
};

fn writing(location: &Location<'_>) -> Result<()> {
    db::changing(location)
}

/// The rooms of the person, the latest first, at most 100.
#[track_caller]
pub fn rooms(after: Option<&str>, limit: u32) -> Result<RoomPage> {
    at(host::chat_rooms(after, limit), Location::caller())
}

/// Some rooms as [`rooms`] shows them, at most 100.
#[track_caller]
pub fn summaries(rooms: &[String]) -> Result<Vec<Room>> {
    at(host::chat_summaries(rooms), Location::caller())
}

#[track_caller]
pub fn open(room: &str) -> Result<Details> {
    at(host::chat_open(room), Location::caller())
}

/// What was said, the oldest first, at most 100. With `thread`, only the answers
/// to that event.
#[track_caller]
pub fn read(room: &str, thread: Option<&str>, position: &Position, limit: u32) -> Result<Timeline> {
    let location = Location::caller();
    at(host::chat_read(room, thread, position, limit), location)
}

/// Some events by id, at most 100.
#[track_caller]
pub fn events(ids: &[String]) -> Result<Vec<Entry>> {
    at(host::chat_events(ids), Location::caller())
}

/// Searches messages for 2 to 200 characters.
#[track_caller]
pub fn find(room: Option<&str>, text: &str, after: Option<&str>, limit: u32) -> Result<Timeline> {
    let location = Location::caller();
    at(host::chat_find(room, text, after, limit), location)
}

/// Which rooms changed since `token`. Without one, only the token to start from.
#[track_caller]
pub fn changes(token: Option<&str>) -> Result<Changes> {
    at(host::chat_changes_since(token), Location::caller())
}

#[track_caller]
pub fn who_types(room: &str) -> Result<Vec<String>> {
    at(host::chat_who_types(room), Location::caller())
}

/// Makes a room and answers its id.
#[track_caller]
pub fn create(wanted: &NewRoom) -> Result<String> {
    let location = Location::caller();
    writing(location)?;
    at(host::chat_create(wanted), location)
}

/// Sends up to 20 messages and answers their ids.
#[track_caller]
pub fn send(messages: &[Message]) -> Result<Vec<String>> {
    let location = Location::caller();
    writing(location)?;
    at(host::chat_send(messages), location)
}

/// Sends a text of 1 byte to 32 KiB and answers its id.
#[track_caller]
pub fn say(room: &str, text: &str, key: &str) -> Result<String> {
    let mut sent = send(&[Message::text(room, text, key)])?;
    sent.pop().ok_or_else(crate::Error::not_found)
}

/// Changes the words of an own message.
#[track_caller]
pub fn edit(room: &str, event: &str, text: &str, key: &str) -> Result<String> {
    let location = Location::caller();
    writing(location)?;
    at(host::chat_edit(room, event, text, key), location)
}

#[track_caller]
pub fn react(room: &str, event: &str, reaction: &str, key: &str) -> Result<String> {
    let location = Location::caller();
    writing(location)?;
    at(host::chat_react(room, event, reaction, key), location)
}

/// Takes a message or a reaction back.
#[track_caller]
pub fn redact(room: &str, event: &str, key: &str) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::chat_redact(room, event, key), location)
}

#[track_caller]
pub fn mark_read(marks: &[Mark]) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::chat_mark_read(marks), location)
}

#[track_caller]
pub fn set_typing(room: &str, typing: bool) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::chat_set_typing(room, typing), location)
}

#[track_caller]
pub fn join(room: &str) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::chat_join(room), location)
}

#[track_caller]
pub fn leave(room: &str) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::chat_leave(room), location)
}

#[track_caller]
pub fn change_membership(room: &str, person: &str, change: MembershipChange) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::chat_change_membership(room, person, change), location)
}

#[track_caller]
pub fn set_role(room: &str, person: &str, role: Role) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::chat_set_role(room, person, role), location)
}

#[track_caller]
pub fn set_room(room: &str, changes: &Settings) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::chat_set_room(room, changes), location)
}

#[track_caller]
pub fn set_notify(room: &str, notify: Notify) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::chat_set_notify(room, notify), location)
}

/// A picture or file of a message, by its `mxc://` address.
#[track_caller]
pub fn media(uri: &str) -> Result<Blob> {
    at(host::chat_open_media(uri), Location::caller())
}
