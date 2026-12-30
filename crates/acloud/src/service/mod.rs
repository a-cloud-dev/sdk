//! A part of the plugin that keeps running and holds connections.
//!
//! A module marked [`service`](macro@crate::service) has a function for each
//! port, marked `#[port(7500, secure)]`. It runs once per connection and only
//! holds the connection: it has no database, no files and no log of its own.
//! Whatever needs them is a function marked `#[step]`, which runs like a request
//! and is awaited.
//!
//! A function marked `#[worker]` runs without a connection, with [`News`] to wait
//! for.
//!
//! [`connect`] opens a connection to another server and [`dns`] finds it.

mod connection;
pub mod dns;
mod event;
mod hall;
mod news;
mod outward;
mod runner;
mod sign_in;
mod step;
mod tell;
mod waiting;
mod workers;

pub use connection::{Connection, Heard, SignedIn};
pub use event::PartEvent;
pub use news::News;
pub use outward::{Trust, connect, connect_secure};
pub use sign_in::SignIn;
#[cfg(all(feature = "testing", not(target_family = "wasm")))]
pub(crate) use sign_in::is_user;
pub use step::{Answer, Step};
pub use waiting::{Waiting, within};

#[doc(hidden)]
pub use outward::Failure;
#[doc(hidden)]
pub use runner::{Open, Task, run};
#[doc(hidden)]
pub use step::{answer, own};
#[doc(hidden)]
pub use tell::tell;
#[doc(hidden)]
pub use workers::Worker;

#[cfg(all(feature = "testing", not(target_family = "wasm")))]
pub(crate) use runner::Runner;

/// A pause in long work of the running part. It gives the part its time for one
/// event anew, so a first walk over many files may take longer than one event
/// may. The part computes no faster than before: it still has its share of the
/// processor. Events that arrive meanwhile wait for the next turn.
pub fn breathe() {
    crate::host::part_breathe();
}
