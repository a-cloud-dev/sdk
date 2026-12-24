//! Live rooms: what each holds, and who may use it.

use super::StandIns;
use crate::__private::{DeclaredResource, LiveRoom};
use crate::blobs::Blob;
use crate::host::{Answer, Fault, FaultKind};
use crate::sharing::{INLINE_STATE, LiveDocument, MOST_STATE, Resource, Right};

pub(super) type Guard = (Vec<Vec<Right>>, Vec<Vec<Right>>);

#[derive(Default)]
pub(super) struct Room {
    held: LiveDocument,
    previous: Option<LiveDocument>,
}

fn key(about: &Resource) -> (String, String) {
    (about.kind().to_owned(), about.id().to_owned())
}

fn check_shape(read: &[Vec<Right>], write: &[Vec<Right>]) -> Answer<()> {
    let sound = |lists: &[Vec<Right>], at_least: usize| {
        (at_least..=10).contains(&lists.len())
            && lists.iter().all(|one_of| (1..=5).contains(&one_of.len()))
    };
    let declared = |right: &Right| {
        let mut kinds = inventory::iter::<DeclaredResource>.into_iter();
        kinds.any(|kind| kind.name == right.kind && kind.actions.contains(&right.action.as_str()))
    };
    if !sound(read, 1) || !sound(write, 0) {
        let message =
            "a guard requires 1 to 10 lists, at most 10 more to write, each of 1 to 5 rights";
        return Err(Fault::new(FaultKind::Invalid, message));
    }
    if !read.iter().chain(write).flatten().all(declared) {
        let message = "an action that the plugin declares for this kind";
        return Err(Fault::new(FaultKind::Invalid, message));
    }
    Ok(())
}

fn live_of(kind: &str) -> Answer<LiveRoom> {
    let mut declared = inventory::iter::<DeclaredResource>.into_iter();
    let found = declared.find(|resource| resource.name == kind);
    found
        .and_then(|resource| resource.live)
        .ok_or_else(|| not_live(kind))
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

    pub(in crate::testing) fn forget_room(&mut self, kind: &str, id: &str) {
        let gone = (kind.to_owned(), id.to_owned());
        self.rooms.remove(&gone);
        self.guards.remove(&gone);
    }

    /// Whether who asks may read, and write.
    fn standing(&self, about: &Resource) -> Answer<(bool, bool)> {
        if self.background {
            return Err(Fault::new(FaultKind::Denied, "only a person enters a room"));
        }
        if about.kind() == "file" {
            return Ok((true, self.file(about.id())?.writable));
        }
        match live_of(about.kind())? {
            LiveRoom::Guarded => {
                let Some((reading, writing)) = self.guards.get(&key(about)) else {
                    return Ok((false, false));
                };
                let reads = self.holds_all(reading);
                Ok((reads, reads && self.holds_all(writing)))
            }
            LiveRoom::Shares(read, write) => {
                let may = |action| {
                    self.sharing
                        .may(&self.acting, about.kind(), about.id(), action)
                };
                let writes = may(write);
                Ok((writes || may(read), writes))
            }
        }
    }

    fn holds_all(&self, lists: &[Vec<Right>]) -> bool {
        let holds = |right: &Right| {
            self.sharing
                .may(&self.acting, &right.kind, &right.id, &right.action)
        };
        lists.iter().all(|one_of| one_of.iter().any(holds))
    }

    pub(super) fn live_guard(
        &mut self,
        about: &Resource,
        read: &[Vec<Right>],
        write: &[Vec<Right>],
    ) -> Answer<()> {
        if !matches!(live_of(about.kind())?, LiveRoom::Guarded) {
            let message = "only a kind that declares live(guarded) takes a guard";
            return Err(Fault::new(FaultKind::Invalid, message));
        }
        check_shape(read, write)?;
        let shares = self
            .sharing
            .may(&self.acting, about.kind(), about.id(), "share");
        if self.background || !shares {
            return Err(Fault::new(FaultKind::Denied, ""));
        }
        let mut rights = read.iter().chain(write).flatten();
        if !rights.all(|right| self.sharing.is_registered(&right.kind, &right.id)) {
            return Err(Fault::new(FaultKind::NotFound, ""));
        }
        self.guards
            .insert(key(about), (read.to_vec(), write.to_vec()));
        Ok(())
    }

    fn room(&mut self, about: &Resource, writes: bool) -> Answer<&mut Room> {
        let (read, write) = self.standing(about)?;
        if !read || (writes && !write) {
            return Err(Fault::new(FaultKind::Denied, ""));
        }
        Ok(self.rooms.entry(key(about)).or_default())
    }

    pub(super) fn live_read(&mut self, about: &Resource) -> Answer<(LiveDocument, Option<Blob>)> {
        let mut document = self.room(about, false)?.held.clone();
        let large = document
            .snapshot
            .take_if(|state| state.len() > INLINE_STATE)
            .map(|state| self.new_blob("state", "text/plain", state.into_bytes()));
        Ok((document, large))
    }

    pub(super) fn live_seed_from(&mut self, about: &Resource, blob: &str) -> Answer<bool> {
        let bytes = self.own_blob(blob)?.bytes.clone();
        let state = String::from_utf8(bytes)
            .map_err(|_| Fault::new(FaultKind::Invalid, "the state is not text"))?;
        self.live_seed(about, &state)
    }

    pub(super) fn live_seed(&mut self, about: &Resource, state: &str) -> Answer<bool> {
        let person = self.acting.clone();
        if state.len() > MOST_STATE {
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
