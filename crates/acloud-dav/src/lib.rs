//! WebDAV for a.cloud plugins, the base of CalDAV and CardDAV.
//!
//! A plugin implements [`Tree`] over its own data and hands every request of
//! its `serve` function to [`Dav::answer`]. See the guide `dav.md`.

extern crate self as acloud_dav;

mod change;
mod condition;
mod entry;
pub mod lines;
mod multistatus;
mod name;
mod object;
mod path;
mod plan;
mod propfind;
mod refusal;
mod report;
mod server;
mod tree;
pub mod xml;

pub use change::{Change, Transfer};
pub use condition::When;
pub use entry::{Entry, File, Saved, Value};
pub use name::{CALDAV, CARDDAV, DAV, Name, names};
pub use path::{encode, principal};
pub use refusal::{Answer, Refusal};
pub use report::{Changes, Results};
pub use server::{Call, Dav};
pub use tree::Tree;
