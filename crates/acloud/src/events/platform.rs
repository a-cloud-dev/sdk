//! The events of the platform itself.

use super::{Elsewhere, Event};

/// A person was removed. The id is theirs.
pub const PERSON_REMOVED: Event<Elsewhere> = Event::of_peer("platform", "person.removed", "person");

/// A group was removed. The id is its own.
pub const GROUP_REMOVED: Event<Elsewhere> = Event::of_peer("platform", "group.removed", "group");

/// Something in a calendar or an address book changed, also from a phone. The
/// id is that of the collection.
pub const COLLECTION_CHANGED: Event<Elsewhere> =
    Event::of_peer("platform", "collection.changed", "calendar");
