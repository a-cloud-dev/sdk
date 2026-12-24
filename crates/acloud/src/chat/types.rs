use serde::Serialize;

use crate::Timestamp;
use crate::blobs::Blob;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Reaction {
    pub key: String,
    pub count: u32,
    pub people: Vec<String>,
    /// The id of the caller's own reaction, to take it back with [`redact`](super::redact).
    pub mine: Option<String>,
}

/// Something that happened in a room, a message among other things.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Entry {
    pub id: String,
    pub room: String,
    pub cursor: u64,
    pub sender: String,
    pub person: Option<String>,
    pub sender_name: String,
    pub kind: String,
    pub state_key: Option<String>,
    pub content: Option<serde_json::Value>,
    pub edited: bool,
    pub redacted: bool,
    pub encrypted: bool,
    pub at: Timestamp,
    pub transaction: Option<String>,
    pub thread: Option<String>,
    pub reply_to: Option<String>,
    pub replies: u32,
    pub reactions: Vec<Reaction>,
}

impl Entry {
    /// Whether somebody said something, rather than that something happened.
    pub fn is_message(&self) -> bool {
        self.kind == "m.room.message"
    }

    /// The words of a message, empty for anything else.
    pub fn text(&self) -> &str {
        let body = self
            .content
            .as_ref()
            .and_then(|content| content.get("body"));
        body.and_then(serde_json::Value::as_str).unwrap_or_default()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub topic: String,
    pub kind: String,
    pub avatar: Option<String>,
    pub encrypted: bool,
    pub invited: bool,
    pub unread: u32,
    pub mentions: u32,
    pub latest: Option<Entry>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct RoomPage {
    pub items: Vec<Room>,
    pub next: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Member {
    pub person: Option<String>,
    pub address: String,
    pub name: String,
    pub membership: String,
    pub power: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Receipt {
    pub person: String,
    pub event: String,
    pub at: Timestamp,
}

/// A room as it looks when it is open.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Details {
    pub room: Room,
    pub members: Vec<Member>,
    pub can_send: bool,
    pub can_invite: bool,
    pub can_manage: bool,
    pub notify: Notify,
    pub receipts: Vec<Receipt>,
    pub typing: Vec<String>,
}

/// Where in a room to read.
#[derive(serde::Serialize, Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum Position {
    #[default]
    Newest,
    Before(String),
    After(String),
    Around(String),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Timeline {
    pub events: Vec<Entry>,
    /// Pass to [`Position::Before`] for what is older.
    pub previous: Option<String>,
    /// Pass to [`Position::After`] for what is newer.
    pub next: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Changes {
    pub rooms: Vec<String>,
    pub token: String,
    /// The token was too old: load everything again.
    pub reset: bool,
}

#[derive(serde::Serialize, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum Content {
    Text(String),
    Emote(String),
    File { blob: String, caption: String },
}

/// A message to send.
#[derive(serde::Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub room: String,
    pub content: Content,
    pub thread: Option<String>,
    pub reply_to: Option<String>,
    pub mentions: Vec<String>,
    /// Sending again with the same key sends once. 1 to 64 bytes.
    pub key: String,
}

impl Message {
    pub fn text(room: impl Into<String>, text: impl Into<String>, key: impl Into<String>) -> Self {
        Self::with(room, Content::Text(text.into()), key)
    }

    pub fn file(
        room: impl Into<String>,
        file: &Blob,
        caption: impl Into<String>,
        key: impl Into<String>,
    ) -> Self {
        let content = Content::File {
            blob: file.id.clone(),
            caption: caption.into(),
        };
        Self::with(room, content, key)
    }

    fn with(room: impl Into<String>, content: Content, key: impl Into<String>) -> Self {
        Self {
            room: room.into(),
            content,
            thread: None,
            reply_to: None,
            mentions: Vec::new(),
            key: key.into(),
        }
    }

    pub fn in_thread(mut self, root: impl Into<String>) -> Self {
        self.thread = Some(root.into());
        self
    }

    pub fn reply_to(mut self, event: impl Into<String>) -> Self {
        self.reply_to = Some(event.into());
        self
    }

    pub fn mention(mut self, person: impl Into<String>) -> Self {
        self.mentions.push(person.into());
        self
    }
}

#[derive(serde::Serialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct NewRoom {
    pub name: String,
    pub people: Vec<String>,
    /// A chat of two people, with exactly one other.
    pub direct: bool,
    /// Creating again with the same key answers the same room.
    pub key: String,
}

/// What to change about a room. What is left out stays.
#[derive(serde::Serialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub name: Option<String>,
    pub topic: Option<String>,
    /// The id of a blob with a picture.
    pub avatar: Option<String>,
}

#[derive(serde::Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    pub room: String,
    pub event: String,
}

#[derive(serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum MembershipChange {
    Invite,
    Remove,
    Ban,
    Unban,
}

#[derive(serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum Role {
    Member,
    Moderator,
    Admin,
}

/// When the person is told about a room.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum Notify {
    #[default]
    Everything,
    Mentions,
    Nothing,
}
