use super::Answer;
use super::bindings::acloud::platform::calls as wit_calls;
use super::bindings::acloud::platform::chat as wit;
use super::services::blob;
use crate::Timestamp;
use crate::blobs::Blob;
use crate::calls::{Call, Participant, Ticket};
use crate::chat::{
    Changes, Content, Details, Entry, Mark, Member, MembershipChange, Message, NewRoom, Notify,
    Position, Reaction, Receipt, Role, Room, RoomPage, Settings, Timeline,
};

fn time(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(i64::try_from(seconds).unwrap_or(i64::MAX))
}

fn entry(found: wit::Event) -> Entry {
    let reaction = |one: wit::Reaction| Reaction {
        key: one.key,
        count: one.count,
        people: one.people,
        mine: one.mine,
    };
    Entry {
        id: found.id,
        room: found.room,
        cursor: found.cursor,
        sender: found.sender,
        person: found.person,
        sender_name: found.sender_name,
        kind: found.kind,
        state_key: found.state_key,
        content: found
            .content
            .and_then(|text| serde_json::from_str(&text).ok()),
        edited: found.is_edited,
        redacted: found.is_redacted,
        encrypted: found.is_encrypted,
        at: time(found.at),
        transaction: found.transaction,
        thread: found.thread,
        reply_to: found.reply_to,
        replies: found.replies,
        reactions: found.reactions.into_iter().map(reaction).collect(),
    }
}

fn entries(found: Vec<wit::Event>) -> Vec<Entry> {
    found.into_iter().map(entry).collect()
}

fn room(found: wit::Room) -> Room {
    Room {
        id: found.id,
        name: found.name,
        topic: found.topic,
        kind: found.kind,
        avatar: found.avatar,
        encrypted: found.is_encrypted,
        invited: found.is_invite,
        unread: found.unread,
        mentions: found.mentions,
        latest: found.latest.map(entry),
    }
}

fn timeline(found: wit::Timeline) -> Timeline {
    Timeline {
        events: entries(found.events),
        previous: found.previous,
        next: found.next,
    }
}

fn notify_out(wanted: Notify) -> wit::Notify {
    match wanted {
        Notify::Everything => wit::Notify::Everything,
        Notify::Mentions => wit::Notify::Mentions,
        Notify::Nothing => wit::Notify::Nothing,
    }
}

fn notify_in(name: &str) -> Notify {
    match name {
        "mentions" => Notify::Mentions,
        "nothing" => Notify::Nothing,
        _ => Notify::Everything,
    }
}

pub(crate) fn chat_rooms(after: Option<&str>, limit: u32) -> Answer<RoomPage> {
    let found = wit::rooms(after, limit)?;
    Ok(RoomPage {
        items: found.items.into_iter().map(room).collect(),
        next: found.next,
    })
}

pub(crate) fn chat_summaries(rooms: &[String]) -> Answer<Vec<Room>> {
    Ok(wit::summaries(rooms)?.into_iter().map(room).collect())
}

pub(crate) fn chat_open(id: &str) -> Answer<Details> {
    let found = wit::open(id)?;
    let member = |one: wit::Member| Member {
        person: one.person,
        address: one.address,
        name: one.name,
        membership: one.membership,
        power: one.power,
    };
    let receipt = |one: wit::Receipt| Receipt {
        person: one.person,
        event: one.event,
        at: time(one.at),
    };
    Ok(Details {
        room: room(found.summary),
        members: found.members.into_iter().map(member).collect(),
        can_send: found.can_send,
        can_invite: found.can_invite,
        can_manage: found.can_manage,
        notify: notify_in(&found.notify),
        receipts: found.receipts.into_iter().map(receipt).collect(),
        typing: found.typing,
    })
}

pub(crate) fn chat_read(
    room: &str,
    thread: Option<&str>,
    position: &Position,
    limit: u32,
) -> Answer<Timeline> {
    let position = match position {
        Position::Newest => wit::Position::Newest,
        Position::Before(at) => wit::Position::Before(at.clone()),
        Position::After(at) => wit::Position::After(at.clone()),
        Position::Around(at) => wit::Position::Around(at.clone()),
    };
    Ok(timeline(wit::read(room, thread, &position, limit)?))
}

pub(crate) fn chat_events(ids: &[String]) -> Answer<Vec<Entry>> {
    Ok(entries(wit::events(ids)?))
}

pub(crate) fn chat_find(
    room: Option<&str>,
    text: &str,
    after: Option<&str>,
    limit: u32,
) -> Answer<Timeline> {
    Ok(timeline(wit::find(room, text, after, limit)?))
}

pub(crate) fn chat_changes_since(token: Option<&str>) -> Answer<Changes> {
    let found = wit::changes_since(token)?;
    Ok(Changes {
        rooms: found.rooms,
        token: found.token,
        reset: found.is_reset,
    })
}

pub(crate) fn chat_who_types(room: &str) -> Answer<Vec<String>> {
    Ok(wit::who_types(room)?)
}

pub(crate) fn chat_create(wanted: &NewRoom) -> Answer<String> {
    Ok(wit::create(&wit::NewRoom {
        name: wanted.name.clone(),
        people: wanted.people.clone(),
        is_direct: wanted.direct,
        key: wanted.key.clone(),
    })?)
}

fn message(wanted: &Message) -> wit::Message {
    let content = match &wanted.content {
        Content::Text(text) => wit::Content::Text(text.clone()),
        Content::Emote(text) => wit::Content::Emote(text.clone()),
        Content::File { blob, caption } => wit::Content::File(wit::FileContent {
            blob: blob.clone(),
            caption: caption.clone(),
        }),
    };
    wit::Message {
        room: wanted.room.clone(),
        content,
        thread: wanted.thread.clone(),
        reply_to: wanted.reply_to.clone(),
        mentions: wanted.mentions.clone(),
        key: wanted.key.clone(),
    }
}

pub(crate) fn chat_send(messages: &[Message]) -> Answer<Vec<String>> {
    let messages: Vec<_> = messages.iter().map(message).collect();
    Ok(wit::send(&messages)?)
}

pub(crate) fn chat_edit(room: &str, event: &str, text: &str, key: &str) -> Answer<String> {
    Ok(wit::edit(room, event, text, key)?)
}

pub(crate) fn chat_react(room: &str, event: &str, reaction: &str, key: &str) -> Answer<String> {
    Ok(wit::react(room, event, reaction, key)?)
}

pub(crate) fn chat_redact(room: &str, event: &str, key: &str) -> Answer<()> {
    Ok(wit::redact(room, event, key)?)
}

pub(crate) fn chat_mark_read(marks: &[Mark]) -> Answer<()> {
    let marks: Vec<_> = marks
        .iter()
        .map(|one| wit::Mark {
            room: one.room.clone(),
            event: one.event.clone(),
        })
        .collect();
    Ok(wit::mark_read(&marks)?)
}

pub(crate) fn chat_set_typing(room: &str, typing: bool) -> Answer<()> {
    Ok(wit::set_typing(room, typing)?)
}

pub(crate) fn chat_join(room: &str) -> Answer<()> {
    Ok(wit::join(room)?)
}

pub(crate) fn chat_leave(room: &str) -> Answer<()> {
    Ok(wit::leave(room)?)
}

pub(crate) fn chat_change_membership(
    room: &str,
    person: &str,
    change: MembershipChange,
) -> Answer<()> {
    let change = match change {
        MembershipChange::Invite => wit::MembershipChange::Invite,
        MembershipChange::Remove => wit::MembershipChange::Remove,
        MembershipChange::Ban => wit::MembershipChange::Ban,
        MembershipChange::Unban => wit::MembershipChange::Unban,
    };
    Ok(wit::change_membership(room, person, change)?)
}

pub(crate) fn chat_set_role(room: &str, person: &str, role: Role) -> Answer<()> {
    let role = match role {
        Role::Member => wit::Role::Member,
        Role::Moderator => wit::Role::Moderator,
        Role::Admin => wit::Role::Admin,
    };
    Ok(wit::set_role(room, person, role)?)
}

pub(crate) fn chat_set_room(room: &str, changes: &Settings) -> Answer<()> {
    let changes = wit::Settings {
        name: changes.name.clone(),
        topic: changes.topic.clone(),
        avatar: changes.avatar.clone(),
    };
    Ok(wit::set_room(room, &changes)?)
}

pub(crate) fn chat_set_notify(room: &str, notify: Notify) -> Answer<()> {
    Ok(wit::set_notify(room, notify_out(notify))?)
}

pub(crate) fn chat_open_media(uri: &str) -> Answer<Blob> {
    Ok(blob(wit::open_media(uri)?))
}

pub(crate) fn calls_available() -> Answer<bool> {
    Ok(wit_calls::available()?)
}

pub(crate) fn calls_active(rooms: &[String]) -> Answer<Vec<Call>> {
    let participant = |one: wit_calls::Participant| Participant {
        person: one.person,
        device: one.device,
    };
    let call = |one: wit_calls::Call| Call {
        room: one.room,
        participants: one.participants.into_iter().map(participant).collect(),
    };
    Ok(wit_calls::active(rooms)?.into_iter().map(call).collect())
}

pub(crate) fn calls_join(room: &str) -> Answer<Ticket> {
    let found = wit_calls::join(room)?;
    Ok(Ticket {
        id: found.id,
        expires_at: time(found.expires_at),
    })
}

pub(crate) fn calls_leave(room: &str) -> Answer<()> {
    Ok(wit_calls::leave(room)?)
}
