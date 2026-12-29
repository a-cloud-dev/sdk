//! What happens to the things of a person who is gone for good.
//!
//! A handler of [`PERSON_REMOVED`](crate::events::platform::PERSON_REMOVED) takes a
//! [`Farewell`]. It answers only while this event is handled, and only for the things
//! of that person.

use std::panic::Location;

use serde::Serialize;

use crate::events::{Delivery, Heard, platform};
use crate::sharing::Share;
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

    /// Lets the thing go with every search entry that names it. Refused while others
    /// still have it.
    #[track_caller]
    pub fn unregister(&self, thing: &Thing) -> Result<()> {
        let of = (thing.kind.as_str(), thing.id.as_str());
        at(host::let_go(&self.event, of), Location::caller())
    }
}
