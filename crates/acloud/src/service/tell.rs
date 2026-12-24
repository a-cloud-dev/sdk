use std::panic::Location;

use crate::{Result, db, error::at, host};

/// Behind `tell` of a module marked `#[acloud::service]`.
#[track_caller]
pub fn tell(name: &str, text: &str) -> Result<()> {
    let location = Location::caller();
    db::join(location)?;
    at(host::tell(name, text), location)
}
