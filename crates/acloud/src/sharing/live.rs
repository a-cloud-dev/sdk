//! The room several people work in at once, and the state it keeps.

use std::panic::Location;

use super::Resource;
use crate::error::{ErrorKind, at};
use crate::{Error, Result, host};

/// The largest state a room holds.
pub(crate) const MOST_STATE: usize = 8 * 1024 * 1024;
/// A larger state goes to and from the server as a blob.
pub(crate) const INLINE_STATE: usize = 512 * 1024;

/// What the room of a thing holds.
#[derive(serde::Serialize, Clone, Debug, Default, PartialEq, Eq)]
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

/// One action with one of your things, as a guard asks for it.
#[derive(serde::Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Right {
    pub(crate) owner: String,
    pub(crate) kind: String,
    pub(crate) id: String,
    pub(crate) action: String,
}

/// Whose rights open a room, built by [`Live::guard`].
#[derive(Debug)]
#[must_use = "a guard counts only once `set` is called"]
pub struct Guard<'a> {
    about: &'a Resource,
    read: Vec<Vec<Right>>,
    write: Vec<Vec<Right>>,
}

impl Guard<'_> {
    /// Who enters holds one of these rights. Every call adds a list, and all
    /// lists count together.
    pub fn require(mut self, one_of: &[Right]) -> Self {
        self.read.push(one_of.to_vec());
        self
    }

    /// Who writes also holds one of these. Without such a list, who enters
    /// writes.
    pub fn require_to_write(mut self, one_of: &[Right]) -> Self {
        self.write.push(one_of.to_vec());
        self
    }

    /// Says the guard, then runs `change`: for a change that shuts people out.
    /// The guard is saved on its own, so a plugin that stops in between, or a
    /// `change` that fails, leaves the room tighter than the page, never wider.
    #[track_caller]
    pub fn restrict<T>(self, change: impl FnOnce() -> Result<T>) -> Result<T> {
        self.set()?;
        change()
    }

    /// Runs `change`, then says the guard: for a change that lets people in.
    /// If `change` fails, the old guard stays.
    #[track_caller]
    pub fn loosen<T>(self, change: impl FnOnce() -> Result<T>) -> Result<T> {
        let changed = change()?;
        self.set()?;
        Ok(changed)
    }

    /// Replaces what was said before. Only a person who may share the thing of
    /// the room can do this.
    #[track_caller]
    pub fn set(self) -> Result<()> {
        let location = Location::caller();
        let mut rights = self.read.iter().chain(&self.write).flatten();
        if rights.any(|right| right.owner != self.about.owner()) {
            let message = "a guard names only things of the plugin of the room";
            return Err(Error::new(ErrorKind::Invalid, message));
        }
        at(
            host::live_guard(self.about, &self.read, &self.write),
            location,
        )
    }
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

    /// The right to do `action` with this thing, for a [`Guard`].
    pub fn right(&self, action: &str) -> Right {
        Right {
            owner: self.owner().to_owned(),
            kind: self.kind().to_owned(),
            id: self.id().to_owned(),
            action: action.to_owned(),
        }
    }
}

impl<'a> Live<'a> {
    /// For a kind that declares `live(guarded)`: says whose rights open this
    /// room. Until it is said, nobody is in it.
    pub fn guard(&self) -> Guard<'a> {
        Guard {
            about: self.about,
            read: Vec::new(),
            write: Vec::new(),
        }
    }

    /// The stored state, to save it elsewhere or to search it.
    #[track_caller]
    pub fn read(&self) -> Result<LiveDocument> {
        let location = Location::caller();
        let (mut document, large) = at(host::live_read(self.about), location)?;
        if let Some(large) = large {
            let state = String::from_utf8(large.bytes()?)
                .map_err(|_| Error::new(ErrorKind::Internal, "the state is not text"))?;
            document.snapshot = Some(state);
        }
        Ok(document)
    }

    /// Fills an empty room. `false` if it already holds something.
    #[track_caller]
    pub fn seed(&self, state: &str) -> Result<bool> {
        let location = Location::caller();
        if state.len() > MOST_STATE {
            let message = "a snapshot is 8 MiB at most";
            return Err(Error::new(ErrorKind::Invalid, message));
        }
        if state.len() <= INLINE_STATE {
            return at(host::live_seed(self.about, state), location);
        }
        let held = crate::blobs::store("state", "text/plain", state.as_bytes())?;
        at(host::live_seed_from(self.about, &held.id), location)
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
