//! The events of the platform itself.

use super::{Delivery, Elsewhere, Event};

macro_rules! platform_events {
    ($($(#[$about:meta])* $constant:ident = $name:literal of $subject:literal;)*) => {
        $(
            $(#[$about])*
            pub const $constant: Event<Elsewhere> = Event::of_peer("platform", $name, $subject);
        )*

        /// Every event of the platform by name.
        #[doc(hidden)]
        pub const NAMES: &[&str] = &[$($name),*];
    };
}

platform_events! {
    /// A person was removed. The id is theirs.
    PERSON_REMOVED = "person.removed" of "person";

    /// A group was removed. The id is its own.
    GROUP_REMOVED = "group.removed" of "group";

    /// Someone joined or left a group, or was switched off or on again. The id is
    /// the group's own. Many changes in a short time arrive once. Read who is in it
    /// now with [`directory::members`](crate::directory::members).
    GROUP_CHANGED = "group.changed" of "group";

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

    /// Files a person lets you read are new, changed or gone. The id is the
    /// person's. Take what happened with [`files::changes`](crate::files::changes).
    READS_CHANGED = "reads.changed" of "person";

    /// A person, or the administrator, took back that you read their files. The
    /// id is the person's. Delete what you kept.
    READING_ENDED = "reading.ended" of "person";

    /// An administrator handed over a thing that the plugin had left to them. Take a
    /// [`Decided`](crate::farewell::Decided). Comes to plugins that hear
    /// [`PERSON_REMOVED`].
    THING_HANDED_OVER = "thing.handed-over" of "thing";

    /// An administrator wants a thing deleted that the plugin had left to them. Take a
    /// [`Decided`](crate::farewell::Decided). Comes to plugins that hear
    /// [`PERSON_REMOVED`].
    THING_DELETED = "thing.deleted" of "thing";
}

/// What only plugins hear that hear [`PERSON_REMOVED`], without a question of its own.
#[doc(hidden)]
pub const DECISIONS: [&str; 2] = [THING_HANDED_OVER.name(), THING_DELETED.name()];

pub(crate) fn is_decision(delivery: &Delivery) -> bool {
    THING_HANDED_OVER.is(delivery) || THING_DELETED.is(delivery)
}
