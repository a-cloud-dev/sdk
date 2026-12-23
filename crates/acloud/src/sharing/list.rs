use std::panic::Location;

use serde::Serialize;

use crate::{Result, error::at, host};

/// How many the server returns at once.
const PAGE: u32 = 1000;

/// A thing the caller may see, with what the caller may do with it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Held {
    pub id: String,
    pub actions: Vec<String>,
}

/// Every thing of this kind on which the caller may do `action`.
///
/// Ask this once for a whole list, never [`Resource::can`](super::Resource::can)
/// for each row. For a table, use
/// [`allowed_to`](crate::db::Select::allowed_to).
#[track_caller]
pub fn accessible(kind: &str, action: &str) -> Result<Vec<Held>> {
    let location = Location::caller();
    let mut found = Vec::new();
    let mut after = None;
    loop {
        let page = host::accessible(kind, action, after.as_deref(), PAGE);
        let (mut held, next) = at(page, location)?;
        found.append(&mut held);
        match next {
            Some(next) => after = Some(next),
            None => return Ok(found),
        }
    }
}
