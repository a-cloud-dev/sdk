//! The events of the platform itself.

use super::{Elsewhere, Event};

macro_rules! platform_events {
    ($($(#[$about:meta])* $constant:ident = $name:literal of $subject:literal;)*) => {
        $(
            $(#[$about])*
            pub const $constant: Event<Elsewhere> = Event::of_peer("platform", $name, $subject);
        )*

        /// Every event of the platform by name, with the one that
        /// [`on_alarm`](crate::on_alarm) takes.
        #[doc(hidden)]
        pub const NAMES: &[&str] = &["collection.alarm", $($name),*];
    };
}

platform_events! {
    /// A person was removed. The id is theirs.
    PERSON_REMOVED = "person.removed" of "person";

    /// A group was removed. The id is its own.
    GROUP_REMOVED = "group.removed" of "group";

    /// A given file, or one inside a given folder, is new or has other content.
    /// Take a [`Node`](crate::files::Node): very many changes arrive as one change
    /// of the folder.
    FILE_CHANGED = "file.changed" of "file";

    /// A given file, or something inside a given folder, is gone or no longer
    /// readable.
    FILE_REMOVED = "file.removed" of "file";

    /// A given folder is gone, was taken back or is no longer readable by who gave
    /// it.
    FOLDER_WITHDRAWN = "folder.withdrawn" of "folder";

    /// Something changed in the mail of a person. The id is theirs. No handler can
    /// read their mail: ask on their next request with `mail::changes`.
    MAIL_CHANGED = "mail.changed" of "person";

    /// Something changed in the rooms of a person. The id is theirs. No handler can
    /// read their rooms: ask on their next request with `chat::changes`.
    CHAT_CHANGED = "chat.changed" of "person";

    /// Something in a calendar or an address book changed, also from a phone. The
    /// id is that of the collection.
    COLLECTION_CHANGED = "collection.changed" of "calendar";
}
