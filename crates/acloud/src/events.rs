//! Tells other plugins that something happened, and hears it from them.
//!
//! An event says what it is about and never carries content. Who hears it asks
//! for the content with the rights of a person.
//!
//! The plugin that publishes declares each event once, with [`event`](macro@crate::event).
//! Others get the declaration with `acloud-plugin add`. Subscriptions are declared by
//! writing a handler in a module marked [`events`](macro@crate::events).

mod declared;
pub mod platform;

use serde::Serialize;

use crate::{Error, Id, Result, Subject, Timestamp};

pub use declared::{About, Elsewhere, Event, Names};

/// What a handler receives. It can arrive twice, so a handler must cope.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Delivery {
    pub id: String,
    /// The plugin that published it.
    pub source: String,
    pub name: String,
    pub subject: Subject,
    pub at: Timestamp,
}

impl Delivery {
    #[doc(hidden)]
    pub fn handed(
        id: String,
        source: String,
        name: String,
        subject: Subject,
        at: Timestamp,
    ) -> Self {
        Self {
            id,
            source,
            name,
            subject,
            at,
        }
    }
}

/// What a handler may take: the [`Id`] of the thing the event is about, its id
/// as text, or the whole [`Delivery`].
#[diagnostic::on_unimplemented(
    message = "a handler takes an `Id`, a `String`, a `files::Node`, a `farewell::Farewell`, a `farewell::Decided` or a `Delivery`",
    label = "`{Self}` cannot be taken from an event"
)]
pub trait Heard: Sized {
    #[doc(hidden)]
    const CONFIRMS: bool = false;

    fn heard(delivery: Delivery) -> Result<Self>;

    #[doc(hidden)]
    fn confirm(_event: &str) -> Result<()> {
        Ok(())
    }
}

impl Heard for Delivery {
    fn heard(delivery: Delivery) -> Result<Self> {
        Ok(delivery)
    }
}

impl Heard for String {
    fn heard(delivery: Delivery) -> Result<Self> {
        Ok(delivery.subject.id)
    }
}

impl Heard for Id {
    fn heard(delivery: Delivery) -> Result<Self> {
        delivery.subject.id.parse().map_err(|_| {
            Error::internal(format!(
                "{} is about something without a number: take a String",
                delivery.name
            ))
        })
    }
}

#[doc(hidden)]
pub fn handle<P: Heard>(delivery: Delivery, work: fn(P) -> Result<()>) -> Result<(), String> {
    let event = delivery.id.clone();
    if platform::is_decision(&delivery) && !P::CONFIRMS {
        return Err(format!(
            "the handler of {} takes a `farewell::Decided`",
            delivery.name
        ));
    }
    crate::handler::run(move || work(P::heard(delivery)?))?;
    crate::handler::run(|| P::confirm(&event))
}
