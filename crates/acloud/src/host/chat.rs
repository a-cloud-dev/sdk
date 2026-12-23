//! What chat and calls need from the server.

use super::native::{Answer, not_offered, with};
use crate::blobs::Blob;
use crate::calls::{Call, Ticket};
use crate::chat::{
    Changes, Details, Entry, Mark, MembershipChange, Message, NewRoom, Notify, Position, Role,
    Room, RoomPage, Settings, Timeline,
};

macro_rules! chat {
    ($($name:ident($($argument:ident: $type:ty),*) -> $answer:ty;)*) => {
        /// Stands in for the chat of the server. See `acloud::testing`.
        pub trait Chatting {
            $(
                fn $name(&mut self, $($argument: $type),*) -> Answer<$answer> {
                    $(let _ = $argument;)*
                    not_offered()
                }
            )*
        }

        $(
            pub(crate) fn $name($($argument: $type),*) -> Answer<$answer> {
                with(|host| match host.chat() {
                    Some(chat) => chat.$name($($argument),*),
                    None => not_offered(),
                })
            }
        )*
    };
}

chat! {
    chat_rooms(after: Option<&str>, limit: u32) -> RoomPage;
    chat_summaries(rooms: &[String]) -> Vec<Room>;
    chat_open(room: &str) -> Details;
    chat_read(room: &str, thread: Option<&str>, position: &Position, limit: u32) -> Timeline;
    chat_events(ids: &[String]) -> Vec<Entry>;
    chat_find(room: Option<&str>, text: &str, after: Option<&str>, limit: u32) -> Timeline;
    chat_changes_since(token: Option<&str>) -> Changes;
    chat_who_types(room: &str) -> Vec<String>;
    chat_create(wanted: &NewRoom) -> String;
    chat_send(messages: &[Message]) -> Vec<String>;
    chat_edit(room: &str, event: &str, text: &str, key: &str) -> String;
    chat_react(room: &str, event: &str, reaction: &str, key: &str) -> String;
    chat_redact(room: &str, event: &str, key: &str) -> ();
    chat_mark_read(marks: &[Mark]) -> ();
    chat_set_typing(room: &str, typing: bool) -> ();
    chat_join(room: &str) -> ();
    chat_leave(room: &str) -> ();
    chat_change_membership(room: &str, person: &str, change: MembershipChange) -> ();
    chat_set_role(room: &str, person: &str, role: Role) -> ();
    chat_set_room(room: &str, changes: &Settings) -> ();
    chat_set_notify(room: &str, notify: Notify) -> ();
    chat_open_media(uri: &str) -> Blob;
    calls_available() -> bool;
    calls_active(rooms: &[String]) -> Vec<Call>;
    calls_join(room: &str) -> Ticket;
    calls_leave(room: &str) -> ();
}
