//! Addresses at which another service reports to your plugin without signing
//! in. Name each kind under `[webhooks]` in `plugin.toml`; the server checks
//! the signature before your code runs.
//!
//! ```ignore
//! let hook = webhooks::open("git", &project.id)?;
//!
//! #[acloud::webhooks]
//! mod outside {
//!     #[webhook]
//!     fn git(about: Id, push: Push) -> Result<()> { .. }
//! }
//! ```
//!
//! A report your handler's type cannot read is written to the log and dropped.
//! A handler that fails is tried again.

use std::fmt::Display;
use std::panic::Location;
use std::str::FromStr;

use serde::de::DeserializeOwned;

use crate::{Error, Result, db, error::at, host};

/// What the other service is told. Both are shown once, so hand them to the
/// person right away.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Hook {
    pub url: String,
    pub secret: String,
}

/// A new address for `about`. An earlier one of the same kind stops working.
#[track_caller]
pub fn open(name: &str, about: impl Display) -> Result<Hook> {
    let location = Location::caller();
    db::changing(location)?;
    let (url, secret) = at(host::hook_open(name, &about.to_string()), location)?;
    Ok(Hook { url, secret })
}

/// For a service that hands out the secret itself.
#[track_caller]
pub fn set_secret(name: &str, about: impl Display, secret: &str) -> Result<()> {
    let location = Location::caller();
    db::changing(location)?;
    let done = host::hook_set_secret(name, &about.to_string(), secret);
    at(done, location)
}

/// The address is gone at once.
#[track_caller]
pub fn close(name: &str, about: impl Display) -> Result<()> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::hook_close(name, &about.to_string()), location)
}

fn about_of<A: FromStr>(about: &str) -> Result<A> {
    about
        .parse()
        .map_err(|_| Error::internal("this webhook is about something unreadable"))
}

#[doc(hidden)]
pub fn handle<A: FromStr, B: DeserializeOwned>(
    about: &str,
    body: &[u8],
    work: fn(A, B) -> Result<()>,
) -> Result<(), String> {
    crate::handler::run(move || match serde_json::from_slice(body) {
        Ok(body) => work(about_of(about)?, body),
        Err(error) => {
            crate::log::warn!("a webhook report could not be read and is dropped: {error}");
            Ok(())
        }
    })
}

#[doc(hidden)]
pub fn handle_raw<A: FromStr>(
    about: &str,
    body: &[u8],
    work: fn(A, Vec<u8>) -> Result<()>,
) -> Result<(), String> {
    crate::handler::run(move || work(about_of(about)?, body.to_vec()))
}
