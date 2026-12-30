//! What happens to the things of a person who is gone for good.
//!
//! A handler of [`PERSON_REMOVED`](crate::events::platform::PERSON_REMOVED) takes a
//! [`Farewell`]. It answers only while this event is handled, and only for the things
//! of that person.

use std::panic::Location;

use serde::Serialize;

use crate::events::{Delivery, Heard, platform};
use crate::sharing::{Resource, Share};
use crate::{Error, Result, error::at, host};

const PAGE: u32 = 100;

/// Who the administrator chose to get the things.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum GivenTo {
    Person(String),
    TeamFolder(String),
    Nobody,
}

/// Something the person owned or could share.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Thing {
    pub kind: String,
    pub id: String,
    /// Whether it belonged to the person alone, or was registered as shared.
    pub is_owned: bool,
    /// Who else has it.
    pub shares: Vec<Share>,
}

impl Thing {
    #[doc(hidden)]
    pub fn handed(kind: String, id: String, is_owned: bool, shares: Vec<Share>) -> Self {
        Self {
            kind,
            id,
            is_owned,
            shares,
        }
    }
}

/// What a handler may do for the things of one person who is gone. Whatever it leaves,
/// the server settles afterwards: what nobody else has is removed, the rest goes to
/// whom the administrator chose or to the list of the administrators.
#[derive(Clone, Debug)]
pub struct Farewell {
    event: String,
    person: String,
}

impl Heard for Farewell {
    fn heard(delivery: Delivery) -> Result<Self> {
        let gone = &platform::PERSON_REMOVED;
        if delivery.source != gone.source() || delivery.name != gone.name() {
            let message = "a `Farewell` comes only with `platform::PERSON_REMOVED`";
            return Err(Error::internal(message));
        }
        Ok(Self {
            event: delivery.id,
            person: delivery.subject.id,
        })
    }
}

impl Farewell {
    /// The id of the person who is gone.
    pub fn person(&self) -> &str {
        &self.person
    }

    #[track_caller]
    pub fn given_to(&self) -> Result<GivenTo> {
        at(host::given_to(&self.event), Location::caller())
    }

    /// What belonged to the person, and what was shared from the start and nobody else
    /// manages, as far as it is not settled yet. Never what belongs to somebody else.
    #[track_caller]
    pub fn things(&self) -> Result<Vec<Thing>> {
        let location = Location::caller();
        let (mut found, mut after) = (Vec::new(), None);
        loop {
            let page = host::things_left(&self.event, after.as_deref(), PAGE);
            let (things, next) = at(page, location)?;
            found.extend(things);
            if next.is_none() {
                return Ok(found);
            }
            after = next;
        }
    }

    /// Makes somebody the owner, or lets them share what has no owner: the person the
    /// administrator chose, or one who already holds `share` on the thing.
    #[track_caller]
    pub fn hand_over(&self, thing: &Thing, person: &str) -> Result<()> {
        let of = (thing.kind.as_str(), thing.id.as_str());
        at(host::hand_over(&self.event, of, person), Location::caller())
    }

    /// Keeps a thing that nobody else has until an administrator hands it over or has it
    /// deleted, which [`Decided`] tells. They see the name, such as an address, and the
    /// size in bytes, never what is inside. When 1,000 things of the plugin wait for them
    /// it is a `Limit`: return it, and the event comes again until there is room.
    #[track_caller]
    pub fn leave(&self, thing: &Thing, name: &str, size: impl Into<Option<u64>>) -> Result<()> {
        let of = (thing.kind.as_str(), thing.id.as_str());
        let left = host::leave(&self.event, of, name, size.into());
        at(left, Location::caller())
    }

    /// Lets the thing go with every search entry that names it. Refused while others
    /// still have it.
    #[track_caller]
    pub fn unregister(&self, thing: &Thing) -> Result<()> {
        let of = (thing.kind.as_str(), thing.id.as_str());
        at(host::let_go(&self.event, of), Location::caller())
    }
}

/// Leaves something to the administrators outside of a farewell, from a job or an event:
/// what is not registered, or what nobody has any more and nobody was chosen to get. Again
/// with another name or size it corrects them.
#[track_caller]
pub fn leave_later(thing: &Resource, name: &str, size: impl Into<Option<u64>>) -> Result<()> {
    let of = (thing.kind(), thing.id());
    at(host::leave_later(of, name, size.into()), Location::caller())
}

/// What an administrator decided about a thing the plugin left to them: who has it now, or
/// that it goes. Comes with [`THING_HANDED_OVER`](platform::THING_HANDED_OVER) and
/// [`THING_DELETED`](platform::THING_DELETED).
///
/// The handler does it and returns `Ok`: that tells the server that it is done. The event
/// comes again until then, so a handler must cope with a repeat.
#[derive(Clone, Debug)]
pub struct Decided {
    event: String,
    kind: String,
    id: String,
}

impl Heard for Decided {
    const CONFIRMS: bool = true;

    fn heard(delivery: Delivery) -> Result<Self> {
        if !platform::is_decision(&delivery) {
            let message = "a `Decided` comes only with `platform::THING_HANDED_OVER` and \
                 `platform::THING_DELETED`";
            return Err(Error::internal(message));
        }
        Ok(Self {
            event: delivery.id,
            kind: delivery.subject.kind,
            id: delivery.subject.id,
        })
    }

    fn confirm(event: &str) -> Result<()> {
        at(host::settled(event), Location::caller())
    }
}

impl Decided {
    pub fn kind(&self) -> &str {
        &self.kind
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    /// Who has the thing now. Nobody when it is to be deleted, or when that person is gone
    /// as well. The thing is then among the [`Farewell::things`] of that person, before or
    /// after this event. Do nothing about it here.
    #[track_caller]
    pub fn new_owner(&self) -> Result<Option<String>> {
        at(host::new_owner(&self.event), Location::caller())
    }
}
