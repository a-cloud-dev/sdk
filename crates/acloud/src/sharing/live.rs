//! The room several people work in at once, and the state it keeps.

use std::panic::Location;

use super::Resource;
use crate::error::at;
use crate::{Result, host};

/// What the room of a thing holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct LiveDocument {
    /// Counts up with every change.
    pub version: u64,
    /// The state a page or a `seed` stored last.
    pub snapshot: Option<String>,
    /// The version the snapshot includes. What came after it is not in it.
    pub snapshot_version: u64,
    /// Whose page stored it.
    pub snapshot_by: Option<String>,
}

/// The live room of one thing. The kind declares
/// `live(read = .., write = ..)`; the kind `file` needs nothing.
#[derive(Clone, Copy, Debug)]
pub struct Live<'a> {
    about: &'a Resource,
}

impl Resource {
    pub fn live(&self) -> Live<'_> {
        Live { about: self }
    }
}

impl Live<'_> {
    /// The stored state, to save it elsewhere or to search it.
    #[track_caller]
    pub fn read(&self) -> Result<LiveDocument> {
        at(host::live_read(self.about), Location::caller())
    }

    /// Fills an empty room. `false` if it already holds something.
    #[track_caller]
    pub fn seed(&self, state: &str) -> Result<bool> {
        at(host::live_seed(self.about, state), Location::caller())
    }

    /// Takes back the last stored state, for one day after it was replaced.
    #[track_caller]
    pub fn revert(&self) -> Result<bool> {
        at(host::live_revert(self.about), Location::caller())
    }

    /// Empties the room. Do this after changing the thing other than in the
    /// room, so that open pages start again from what you hold.
    #[track_caller]
    pub fn clear(&self) -> Result<()> {
        at(host::live_clear(self.about), Location::caller())
    }
}
