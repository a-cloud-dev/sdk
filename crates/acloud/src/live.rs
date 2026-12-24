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

/// [`changed`] for many things in one call. Open pages load again one time.
#[track_caller]
pub fn changed_all<S: Into<Subject> + Clone>(about: &[S]) -> Result<()> {
    let location = Location::caller();
    db::join(location)?;
    let about: Vec<Subject> = about.iter().cloned().map(Into::into).collect();
    at(host::changed_all(&about), location)
}
