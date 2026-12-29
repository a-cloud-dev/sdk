//! Keys for other services. They can be set and used, never read back.
//! A key under `[secrets]` is set for the one server it may be sent to, and
//! [`fetch`](crate::fetch) sends it without the plugin seeing it. A key under
//! `[signing]` is never sent: it signs tokens, or bytes if a.cloud makes it.

use std::borrow::Cow;
use std::panic::Location;

use serde::Serialize;

use crate::servers::Server;
use crate::{Error, ErrorKind, Result, db, error::at, host};

/// Keeps a key you name under `[signing]`. It is never sent anywhere.
#[track_caller]
pub fn set(name: &str, value: &str) -> Result<()> {
    keep(name, value, "")
}

/// Keeps a key you name under `[secrets]` for the one server it may be sent to:
/// an entered [`Server`](crate::servers::Server), a host from `[fetch]` or a
/// [`Reach`] from `[connects]`. A server on a port of its own gets the key on that
/// port only.
#[track_caller]
pub fn set_for(name: &str, value: &str, server: &(impl Destination + ?Sized)) -> Result<()> {
    keep(name, value, &server.address())
}

/// Like [`set_for`], for a key that belongs to the person who asks, such as the
/// password of their mailbox. It goes when their account is deleted and is not
/// used while the account is disabled. Put the person or a number of your own into
/// the name, such as `mailbox:7`: a name that belongs to somebody else, or to the
/// plugin, is [`ErrorKind::Conflict`]. Every part of the plugin can use the key by
/// its name, whoever is asking.
#[track_caller]
pub fn set_mine(name: &str, value: &str, server: &(impl Destination + ?Sized)) -> Result<()> {
    let location = Location::caller();
    db::changing(location)?;
    at(
        host::secret_set_mine(name, value, &server.address()),
        location,
    )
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

/// A server under `[connects]`. A key set for it leaves only with
/// [`send_secret`](crate::service::Connection::send_secret), over a connection
/// to this name and port. Its name needs no line under `[secrets]`: those are the
/// keys an administrator can type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reach<'a> {
    /// The name under `[connects]` in `plugin.toml`.
    pub name: &'a str,
    pub server: &'a str,
    pub port: u16,
}

impl Destination for Reach<'_> {
    fn address(&self) -> Cow<'_, str> {
        format!("{}@{}:{}", self.name, self.server, self.port).into()
    }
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

/// Of all people only the owner removes a key kept with [`set_mine`], for anyone else
/// this is [`ErrorKind::Conflict`]. A job or a worker, where nobody is asking, removes
/// it too, but does not set the name again in the same transaction.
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

/// Signs bytes with RSA-2048 and SHA-256 (PKCS #1 v1.5) with a key a.cloud
/// made and never shows: what DKIM calls `rsa-sha256`. The key is named under
/// `[signing]` with `kind = "rsa-sha256"`. At most 64 KiB at once.
///
/// Fails with [`ErrorKind::NotFound`](crate::ErrorKind::NotFound) until
/// [`public_key`] was asked for: a signature nobody can check yet is refused by
/// whoever receives it.
#[track_caller]
pub fn sign(name: &str, content: &[u8]) -> Result<Vec<u8>> {
    let signed = at(host::secret_sign_bytes(name, content), Location::caller());
    signed.map_err(|error| {
        if error.kind() != ErrorKind::NotFound {
            return error;
        }
        let message = format!(
            "There is no key \"{name}\" yet: call secrets::public_key first and publish it."
        );
        Error::new(ErrorKind::NotFound, message)
    })
}

/// The public half of the key [`sign`] uses, as Base64 of its X.509 form
/// (`SubjectPublicKeyInfo`), for others to check signatures with. The first
/// call makes the key.
#[track_caller]
pub fn public_key(name: &str) -> Result<String> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::secret_public_key(name), location)
}
