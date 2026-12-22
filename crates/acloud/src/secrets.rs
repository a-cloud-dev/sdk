//! Keys for other services. They can be set and used, never read back.
//! Each key is set together with the one host it may be sent to.
//! [`fetch`](crate::fetch) sends one without the plugin seeing it.

use std::panic::Location;

use crate::{Result, db, error::at, host};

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
