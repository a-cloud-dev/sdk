//! Keys for other services. They can be set and used, never read back.
//! Each key is set together with the one host it may be sent to.
//! [`fetch`](crate::fetch) sends one without the plugin seeing it.

use std::panic::Location;

use serde::Serialize;

use crate::{Error, Result, db, error::at, host};

#[track_caller]
pub fn set(name: &str, value: &str, server: &str) -> Result<()> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::secret_set(name, value, server), location)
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

/// An HS256 token signed with the key `name`, for a server that asks for one.
/// `claims` need `exp`, at most six hours ahead. The key itself stays unseen.
#[track_caller]
pub fn sign_jwt(name: &str, claims: &impl Serialize) -> Result<String> {
    let location = Location::caller();
    let claims = serde_json::to_string(claims).map_err(Error::internal)?;
    at(host::secret_sign(name, &claims), location)
}
