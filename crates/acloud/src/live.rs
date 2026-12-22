//! Open pages load again when something changed.

use std::panic::Location;

use crate::{Result, Subject, db, error::at, host};

/// Says that this changed, never what. Pages load again with their own rights.
#[track_caller]
pub fn changed(about: impl Into<Subject>) -> Result<()> {
    let location = Location::caller();
    db::join(location)?;
    at(host::changed(&about.into()), location)
}
