//! What the plugin adds to the frame around it: a number at its entry in the
//! navigation and lines on the home page. The server asks all plugins at once
//! and does not wait for slow ones.
//!
//! Write the functions in a module marked [`shell`](macro@crate::shell).

use serde::Serialize;

use crate::{Result, Subject, Timestamp, db, handler};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AgendaEntry {
    pub about: Subject,
    pub title: String,
    pub detail: String,
    /// The page of the plugin it opens.
    pub path: String,
    pub starts_at: Option<Timestamp>,
}

#[doc(hidden)]
pub fn badge(count: impl FnOnce() -> Result<u32>) -> std::result::Result<u32, String> {
    db::run(true, count).map_err(handler::failed)
}

#[doc(hidden)]
pub fn agenda(
    start: Timestamp,
    end: Timestamp,
    limit: u32,
    entries: impl FnOnce(Timestamp, Timestamp, u32) -> Result<Vec<AgendaEntry>>,
) -> std::result::Result<Vec<AgendaEntry>, String> {
    #[cfg(not(target_family = "wasm"))]
    let _reading = crate::host::reading_tool(true);
    db::run(true, || entries(start, end, limit)).map_err(handler::failed)
}
