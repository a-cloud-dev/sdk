use std::marker::PhantomData;
use std::panic::Location;

use super::Delivery;
use crate::db::{self, Table};
use crate::{Id, Result, Subject, error::at, host};

/// What the events of a plugin can be about. Every table is one.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is nothing this plugin publishes events about",
    label = "events are about a table of this plugin"
)]
pub trait About {
    const KIND: &'static str;
}

impl<T: Table> About for T {
    const KIND: &'static str = T::NAME;
}

/// What says which thing an event is about: a row or its id.
pub trait Names<T> {
    fn subject_id(&self) -> String;
}

impl<T: Table> Names<T> for &T {
    fn subject_id(&self) -> String {
        self.key().to_string()
    }
}

impl<T> Names<T> for Id {
    fn subject_id(&self) -> String {
        self.to_string()
    }
}

/// Stands for the things of another plugin. Only their plugin publishes events
/// about them.
#[derive(Debug)]
pub enum Elsewhere {}

/// An event that a plugin publishes, declared once with
/// [`event`](macro@crate::event).
#[derive(Debug)]
pub struct Event<T> {
    source: &'static str,
    name: &'static str,
    kind: &'static str,
    about: PhantomData<fn() -> T>,
}

impl<T> Clone for Event<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Event<T> {}

impl<T: About> Event<T> {
    #[doc(hidden)]
    pub const fn declared(source: &'static str, name: &'static str) -> Self {
        Self::of_peer(source, name, T::KIND)
    }

    /// Publishes the event. It leaves when the changes of the request are saved,
    /// and not at all if the request fails.
    #[track_caller]
    pub fn publish(&self, about: impl Names<T>) -> Result<()> {
        let location = Location::caller();
        db::join(location)?;
        let subject = Subject::new(self.kind, about.subject_id());
        at(host::publish(self.name, &subject), location)
    }
}

impl<T> Event<T> {
    #[doc(hidden)]
    pub const fn of_peer(source: &'static str, name: &'static str, kind: &'static str) -> Self {
        Self {
            source,
            name,
            kind,
            about: PhantomData,
        }
    }

    /// The plugin that publishes it.
    pub const fn source(&self) -> &'static str {
        self.source
    }

    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// The kind of thing it is about.
    pub const fn kind(&self) -> &'static str {
        self.kind
    }

    #[doc(hidden)]
    pub fn is(&self, delivery: &Delivery) -> bool {
        delivery.source == self.source && delivery.name == self.name
    }
}
