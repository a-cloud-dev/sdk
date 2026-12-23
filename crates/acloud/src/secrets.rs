//! Keys for other services. They can be set and used, never read back.
//! A key under `[secrets]` is set for the one server it may be sent to, and
//! [`fetch`](crate::fetch) sends it without the plugin seeing it. A key under
//! `[signing]` is never sent: it signs tokens.

use std::borrow::Cow;
use std::panic::Location;

use serde::Serialize;

use crate::servers::Server;
use crate::{Error, Result, db, error::at, host};

/// Keeps a key you name under `[signing]`. It is never sent anywhere.
#[track_caller]
pub fn set(name: &str, value: &str) -> Result<()> {
    keep(name, value, "")
}

/// Keeps a key you name under `[secrets]` for the one server it may be sent to:
/// an entered [`Server`](crate::servers::Server) or a host from `[fetch]`. A
/// server on a port of its own gets the key on that port only.
#[track_caller]
pub fn set_for(name: &str, value: &str, server: &(impl Destination + ?Sized)) -> Result<()> {
    keep(name, value, &server.address())
}

#[track_caller]
fn keep(name: &str, value: &str, server: &str) -> Result<()> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::secret_set(name, value, server), location)
}

/// A server a key can be kept for.
pub trait Destination {
    fn address(&self) -> Cow<'_, str>;
}

impl Destination for str {
    fn address(&self) -> Cow<'_, str> {
        self.into()
    }
}

impl Destination for String {
    fn address(&self) -> Cow<'_, str> {
        self.as_str().into()
    }
}

impl Destination for Server {
    fn address(&self) -> Cow<'_, str> {
        self.authority().into()
    }
}

#[track_caller]
pub fn is_set(name: &str) -> Result<bool> {
    at(host::secret_is_set(name), Location::caller())
}

#[track_caller]
pub fn remove(name: &str) -> Result<()> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::secret_remove(name), location)
}

/// An HS256 token signed with the `[signing]` key `name`, to hand to whoever
/// accepts that key. `claims` need `exp`, at most six hours ahead. To put such
/// a token into a request, use
/// [`bearer_signed`](crate::fetch::Request::bearer_signed).
#[track_caller]
pub fn sign_jwt(name: &str, claims: &impl Serialize) -> Result<String> {
    let location = Location::caller();
    let claims = serde_json::to_string(claims).map_err(Error::internal)?;
    at(host::secret_sign(name, &claims), location)
}
