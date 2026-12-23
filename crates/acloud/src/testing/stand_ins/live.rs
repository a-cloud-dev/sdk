//! Live rooms: what each holds, and who may use it.

use super::StandIns;
use crate::__private::DeclaredResource;
use crate::host::{Answer, Fault, FaultKind};
use crate::sharing::{LiveDocument, Resource};

const MAX_SNAPSHOT: usize = 8 * 1024 * 1024;

#[derive(Default)]
pub(super) struct Room {
    held: LiveDocument,
    previous: Option<LiveDocument>,
}

fn key(about: &Resource) -> (String, String) {
    (about.kind().to_owned(), about.id().to_owned())
}

fn not_live(kind: &str) -> Fault {
    let message =
        format!("declare live(read = .., write = ..) in the #[acloud::resource] of {kind}");
    Fault::new(FaultKind::Invalid, message)
}

impl StandIns {
    /// Stands in for an open page that stored its state in a room.
    pub fn page_stored(&mut self, about: &Resource, person: &str, state: &str) {
        let room = self.rooms.entry(key(about)).or_default();
        room.previous = Some(room.held.clone());
        room.held.version += 1;
        room.held.snapshot_version = room.held.version;
        room.held.snapshot = Some(state.to_owned());
        room.held.snapshot_by = Some(person.to_owned());
    }

    /// Whether who asks may read, and write.
    fn standing(&self, about: &Resource) -> Answer<(bool, bool)> {
        if self.background {
            return Err(Fault::new(FaultKind::Denied, "only a person enters a room"));
        }
        if about.kind() == "file" {
            return Ok((true, self.file(about.id())?.writable));
        }
        let mut declared = inventory::iter::<DeclaredResource>.into_iter();
        let found = declared.find(|resource| resource.name == about.kind());
        let (read, write) = found
            .and_then(|resource| resource.live)
            .ok_or_else(|| not_live(about.kind()))?;
        let may = |action| {
            self.sharing
                .may(&self.acting, about.kind(), about.id(), action)
        };
        let writes = may(write);
        Ok((writes || may(read), writes))
    }

    fn room(&mut self, about: &Resource, writes: bool) -> Answer<&mut Room> {
        let (read, write) = self.standing(about)?;
        if !read || (writes && !write) {
            return Err(Fault::new(FaultKind::Denied, ""));
        }
        Ok(self.rooms.entry(key(about)).or_default())
    }

    pub(super) fn live_read(&mut self, about: &Resource) -> Answer<LiveDocument> {
        Ok(self.room(about, false)?.held.clone())
    }

    pub(super) fn live_seed(&mut self, about: &Resource, state: &str) -> Answer<bool> {
        let person = self.acting.clone();
        if state.len() > MAX_SNAPSHOT {
            let message = "a snapshot is 8 MiB at most";
            return Err(Fault::new(FaultKind::Invalid, message));
        }
        let room = self.room(about, true)?;
        let held = &mut room.held;
        if held.snapshot.is_some() || held.snapshot_version != held.version {
            return Ok(false);
        }
        held.version += 1;
        held.snapshot_version = held.version;
        held.snapshot = Some(state.to_owned());
        held.snapshot_by = Some(person);
        Ok(true)
    }

    pub(super) fn live_revert(&mut self, about: &Resource) -> Answer<bool> {
        let room = self.room(about, true)?;
        let Some(previous) = room.previous.take() else {
            return Ok(false);
        };
        room.held = previous;
        Ok(true)
    }

    pub(super) fn live_clear(&mut self, about: &Resource) -> Answer<()> {
        let room = self.room(about, true)?;
        let version = room.held.version + 1;
        room.previous = None;
        room.held = LiveDocument {
            version,
            snapshot_version: version,
            ..LiveDocument::default()
        };
        Ok(())
    }
}
