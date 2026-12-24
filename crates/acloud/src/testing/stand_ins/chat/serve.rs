//! The answers to the plugin. Only a person chats.

use super::{Answer, FaultKind, fault};
use crate::blobs::Blob;
use crate::calls::Call;
use crate::chat::{
    Changes, Content, Details, Entry, Mark, MembershipChange, Message, NewRoom, Notify, Position,
    Role, Room, RoomPage, Settings, Timeline,
};
use crate::host::Chatting;
use crate::testing::stand_ins::{Local, StandIns};

impl StandIns {
    fn chatter(&self) -> Answer<String> {
        if self.background {
            return fault(FaultKind::Denied, "only a person chats");
        }
        Ok(self.acting.clone())
    }

    fn file_of(&self, message: &Message) -> Answer<Option<Blob>> {
        let Content::File { blob, .. } = &message.content else {
            return Ok(None);
        };
        let found = self.own_blob(blob)?.blob.clone();
        if found.size > MAX_FILE {
            return fault(FaultKind::Limit, "a file is 256 MiB at most");
        }
        Ok(Some(found))
    }
}

const MAX_FILE: u64 = 256 * 1024 * 1024;
const MAX_AVATAR: u64 = 5 * 1024 * 1024;

impl StandIns {
    fn avatar(&self, blob: &str) -> Answer<()> {
        let found = &self.own_blob(blob)?.blob;
        if found.size > MAX_AVATAR {
            return fault(FaultKind::Limit, "an avatar is 5 MiB at most");
        }
        if !found.media_type.starts_with("image/") {
            return fault(FaultKind::Invalid, "an avatar is an image");
        }
        Ok(())
    }
}

macro_rules! own {
    ($($name:ident($($argument:ident: $type:ty),*) -> $answer:ty
        = |$held:ident, $person:ident| $work:expr;)*) => {$(
        fn $name(&mut self, $($argument: $type),*) -> Answer<$answer> {
            let $held = &mut *self.0.borrow_mut();
            let $person = $held.chatter()?;
            $work
        }
    )*};
}

impl Chatting for Local {
    own! {
        chat_rooms(after: Option<&str>, limit: u32) -> RoomPage
            = |held, person| held.chat.room_page(&person, after, limit);
        chat_summaries(rooms: &[String]) -> Vec<Room>
            = |held, person| held.chat.summaries_of(&person, rooms);
        chat_open(room: &str) -> Details = |held, person| held.chat.details(&person, room);
        chat_read(room: &str, thread: Option<&str>, position: &Position, limit: u32) -> Timeline
            = |held, person| held.chat.timeline(&person, (room, thread), position, limit);
        chat_events(ids: &[String]) -> Vec<Entry>
            = |held, person| held.chat.events_of(&person, ids);
        chat_find(room: Option<&str>, text: &str, after: Option<&str>, limit: u32) -> Timeline
            = |held, person| held.chat.found(&person, room, (text, after), limit);
        chat_changes_since(token: Option<&str>) -> Changes
            = |held, person| held.chat.changes(&person, token);
        chat_who_types(room: &str) -> Vec<String>
            = |held, person| held.chat.typists(&person, room);
        chat_create(wanted: &NewRoom) -> String
            = |held, person| held.chat.create(&person, wanted);
        chat_send(messages: &[Message]) -> Vec<String> = |held, person| {
            let mut wanted = Vec::with_capacity(messages.len());
            for message in messages {
                wanted.push((message, held.file_of(message)?));
            }
            held.chat.send(&person, &wanted)
        };
        chat_edit(room: &str, event: &str, text: &str, key: &str) -> String
            = |held, person| held.chat.edit(&person, room, (event, text), key);
        chat_react(room: &str, event: &str, reaction: &str, key: &str) -> String
            = |held, person| held.chat.react(&person, room, (event, reaction), key);
        chat_redact(room: &str, event: &str, key: &str) -> ()
            = |held, person| held.chat.redact(&person, room, event, key);
        chat_mark_read(marks: &[Mark]) -> ()
            = |held, person| held.chat.mark_read(&person, marks);
        chat_set_typing(room: &str, typing: bool) -> ()
            = |held, person| held.chat.set_typing(&person, room, typing);
        chat_join(room: &str) -> () = |held, person| held.chat.join(&person, room);
        chat_leave(room: &str) -> () = |held, person| held.chat.leave(&person, room);
        chat_change_membership(room: &str, other: &str, change: MembershipChange) -> ()
            = |held, person| held.chat.change_membership(&person, room, (other, change));
        chat_set_role(room: &str, other: &str, role: Role) -> ()
            = |held, person| held.chat.set_role(&person, room, other, role);
        chat_set_room(room: &str, changes: &Settings) -> () = |held, person| {
            if let Some(avatar) = &changes.avatar {
                held.avatar(avatar)?;
            }
            held.chat.set_room(&person, room, changes)
        };
        chat_set_notify(room: &str, notify: Notify) -> ()
            = |held, person| held.chat.set_notify(&person, room, notify);
        chat_open_media(uri: &str) -> Blob = |held, _person| {
            let id = uri.strip_prefix("mxc://example.org/").unwrap_or_default();
            held.lend(id)
        };
        calls_available() -> bool = |held, _person| Ok(!held.chat.no_calls);
        calls_active(rooms: &[String]) -> Vec<Call>
            = |held, person| held.chat.active(&person, rooms);
        calls_leave(room: &str) -> () = |held, person| held.chat.leave_call(&person, room);
    }
}
