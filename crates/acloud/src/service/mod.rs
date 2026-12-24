//! A part of the plugin that keeps running and holds connections.
//!
//! A module marked [`service`](macro@crate::service) has a function for each
//! port, marked `#[port(7500, secure)]`. It runs once per connection and only
//! holds the connection: it has no database, no files and no log of its own.
//! Whatever needs them is a function marked `#[step]`, which runs like a request
//! and is awaited.
//!
//! [`connect`] opens a connection to another server and [`dns`] finds it.

mod connection;
pub mod dns;
mod event;
mod hall;
mod outward;
mod runner;
mod step;
mod tell;
mod waiting;

pub use connection::{Connection, Heard, SignedIn};
pub use event::PartEvent;
pub use outward::{Trust, connect, connect_secure};
pub use step::{Answer, Step};
pub use waiting::Waiting;

#[doc(hidden)]
pub use outward::Failure;
#[doc(hidden)]
pub use runner::{Open, Task, run};
#[doc(hidden)]
pub use step::{answer, own};
#[doc(hidden)]
pub use tell::tell;

#[cfg(all(feature = "testing", not(target_family = "wasm")))]
pub(crate) use runner::Runner;
