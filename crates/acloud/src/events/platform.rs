//! The events of the platform itself.

use super::{Elsewhere, Event};

/// A person was removed. The id is theirs.
pub const PERSON_REMOVED: Event<Elsewhere> = Event::of_peer("platform", "person.removed", "person");

/// A group was removed. The id is its own.
pub const GROUP_REMOVED: Event<Elsewhere> = Event::of_peer("platform", "group.removed", "group");

/// A given file, or one inside a given folder, is new or has other content.
/// Take a [`Node`](crate::files::Node): very many changes arrive as one change
/// of the folder.
pub const FILE_CHANGED: Event<Elsewhere> = Event::of_peer("platform", "file.changed", "file");

/// A given file, or something inside a given folder, is gone or no longer
/// readable.
pub const FILE_REMOVED: Event<Elsewhere> = Event::of_peer("platform", "file.removed", "file");

/// A given folder is gone, was taken back or is no longer readable by who gave
/// it.
pub const FOLDER_WITHDRAWN: Event<Elsewhere> =
    Event::of_peer("platform", "folder.withdrawn", "folder");

/// Something changed in the mail of a person. The id is theirs. No handler can
/// read their mail: ask on their next request with `mail::changes`.
pub const MAIL_CHANGED: Event<Elsewhere> = Event::of_peer("platform", "mail.changed", "person");

/// Something changed in the rooms of a person. The id is theirs. No handler can
/// read their rooms: ask on their next request with `chat::changes`.
pub const CHAT_CHANGED: Event<Elsewhere> = Event::of_peer("platform", "chat.changed", "person");

/// Something in a calendar or an address book changed, also from a phone. The
/// id is that of the collection.
pub const COLLECTION_CHANGED: Event<Elsewhere> =
    Event::of_peer("platform", "collection.changed", "calendar");
