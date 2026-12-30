//! Consent to read all of a person's files of a kind, kept in memory.

use std::collections::BTreeMap;

use super::{Asker, StandIns, StoredFile, watch};
use crate::Timestamp;
use crate::blobs::Blob;
use crate::files::{
    Changes, Entry, EntryKind, Listing, Part, Reader, Readers, Reading, ReadingState,
};
use crate::host::{Fault, FaultKind};

type Answer<T> = Result<T, Fault>;

const MAX_PAGE: u32 = 500;

pub(super) struct Consent {
    kinds: Vec<String>,
    with_shared: bool,
    since: Timestamp,
    cursor: u64,
    told: BTreeMap<String, String>,
}

fn refused<T>(kind: FaultKind, message: &str) -> Answer<T> {
    Err(Fault::new(kind, message))
}

fn is_of(kind: &str, media_type: &str) -> bool {
    match kind.strip_suffix('*') {
        Some(family) => media_type.starts_with(family),
        None => media_type == kind,
    }
}

impl StandIns {
    /// What a person does when a.cloud asks: lets the plugin read all their
    /// files of these kinds, with those shared with them if `with_shared`.
    pub fn allow_reading(&mut self, person: &str, kinds: &[&str], with_shared: bool) {
        let consent = Consent {
            kinds: kinds.iter().map(|kind| (*kind).to_owned()).collect(),
            with_shared,
            since: Timestamp::now(),
            cursor: 0,
            told: BTreeMap::new(),
        };
        self.consents.insert(person.to_owned(), consent);
        watch::tell(&mut self.told, "reads.changed", "person", person, person);
    }

    /// The person takes it back.
    pub fn take_back_reading(&mut self, person: &str) {
        if self.consents.remove(person).is_some() {
            watch::tell(&mut self.told, "reading.ended", "person", person, person);
        }
    }

    pub(super) fn is_read_by(&self, person: &str, file: &StoredFile) -> bool {
        let Some(consent) = self.consents.get(person) else {
            return false;
        };
        let is_of_kind = consent
            .kinds
            .iter()
            .any(|kind| is_of(kind, &file.entry.media_type));
        let is_theirs =
            file.owner == person || consent.with_shared && self.opens(person, &file.entry.id);
        file.entry.kind == EntryKind::File && is_of_kind && is_theirs
    }

    pub(super) fn tell_readers(&mut self, id: &str) {
        let Some(file) = self.stored_file(id) else {
            return;
        };
        let readers: Vec<String> = self
            .consents
            .keys()
            .filter(|person| self.is_read_by(person, file))
            .cloned()
            .collect();
        for person in readers {
            watch::tell(&mut self.told, "reads.changed", "person", &person, &person);
        }
    }

    fn declared_to_read(&self) -> Answer<()> {
        let is_silent = self.declared.as_ref().is_some_and(|one| !one.reads_all());
        if is_silent {
            return refused(FaultKind::NotFound, "name the kinds in [[reads_all]]");
        }
        Ok(())
    }

    fn by_consent(&self, named: Option<&str>) -> Answer<String> {
        if self.asker == Asker::Assistant {
            return refused(FaultKind::Denied, "an assistant reads nothing this way");
        }
        self.declared_to_read()?;
        self.holder(named)
    }

    fn agreed(&self, named: Option<&str>) -> Answer<String> {
        let person = self.by_consent(named)?;
        if !self.consents.contains_key(&person) {
            return refused(FaultKind::Denied, "this person has not agreed");
        }
        Ok(person)
    }

    fn holder(&self, named: Option<&str>) -> Answer<String> {
        if self.asker == Asker::Webhook && named.is_some() {
            return refused(FaultKind::Denied, "a webhook acts for nobody");
        }
        match (self.background, named) {
            (true, Some(named)) => Ok(named.to_owned()),
            (true, None) => refused(FaultKind::Invalid, "name the person"),
            (false, Some(named)) if named != self.acting => {
                refused(FaultKind::Denied, "this is another person")
            }
            (false, _) => Ok(self.acting.clone()),
        }
    }

    fn read_of(&self, person: &str) -> impl Iterator<Item = Entry> {
        let files = self.files.iter();
        files
            .filter(move |file| self.is_read_by(person, file))
            .map(|file| Entry {
                writable: false,
                ..file.entry.clone()
            })
    }

    pub(super) fn reading(&self, person: Option<&str>) -> Answer<Reading> {
        let consent = self.consents.get(&self.by_consent(person)?);
        Ok(Reading {
            state: match consent {
                Some(_) => ReadingState::Given,
                None => ReadingState::NotAsked,
            },
            kinds: consent.map(|one| one.kinds.clone()).unwrap_or_default(),
            with_shared: consent.is_some_and(|one| one.with_shared),
            since: consent.map(|one| one.since),
        })
    }

    pub(super) fn readers(&self) -> Answer<Readers> {
        if !self.background {
            return refused(FaultKind::Denied, "only jobs and events ask this");
        }
        let readers = self.consents.iter().map(|(person, consent)| Reader {
            person: person.clone(),
            kinds: consent.kinds.clone(),
            with_shared: consent.with_shared,
            since: consent.since,
        });
        Ok(Readers {
            readers: readers.collect(),
            next: None,
        })
    }

    pub(super) fn mine(&self, person: Option<&str>, part: Part<'_>) -> Answer<Listing> {
        let person = self.agreed(person)?;
        let consent = self.consents.get(&person);
        if !consent.is_some_and(|one| one.kinds.iter().any(|kind| kind == part.kind)) {
            return refused(FaultKind::Denied, "this kind was not agreed to");
        }
        let mut found: Vec<Entry> = self
            .read_of(&person)
            .filter(|entry| is_of(part.kind, &entry.media_type))
            .collect();
        if part.newest_first {
            found.reverse();
        }
        let start = found
            .iter()
            .position(|entry| Some(entry.id.as_str()) == part.after);
        found.drain(..start.map_or(0, |at| at + 1));
        let limit = part.limit.clamp(1, MAX_PAGE) as usize;
        let has_more = found.len() > limit;
        found.truncate(limit);
        let next = found.last().filter(|_| has_more);
        let next = next.map(|last| last.id.clone());
        Ok(Listing {
            entries: found,
            next,
        })
    }

    pub(super) fn open_for(&mut self, person: &str, id: &str) -> Answer<Blob> {
        let person = self.by_consent(Some(person))?;
        let file = self.stored_file(id);
        let Some(blob) = file
            .filter(|file| self.is_read_by(&person, file))
            .map(|file| file.blob.clone())
        else {
            return refused(FaultKind::NotFound, "there is no such file");
        };
        self.lend(&blob)
    }

    pub(super) fn picture(&self, person: Option<&str>, id: &str) -> Answer<Vec<u8>> {
        let file = match person {
            Some(named) => {
                let person = self.by_consent(Some(named))?;
                let file = self.stored_file(id);
                file.filter(|file| self.is_read_by(&person, file))
            }
            None => self.reached(&self.holder(None)?, id),
        };
        let Some(file) = file else {
            return refused(FaultKind::NotFound, "there is no such file");
        };
        if !file.entry.media_type.starts_with("image/") {
            return refused(FaultKind::Invalid, "no picture a.cloud can draw");
        }
        let content = self.blob(&file.blob).map(|(bytes, _)| bytes.to_vec());
        content.map_or_else(|| refused(FaultKind::NotFound, "there is no such file"), Ok)
    }

    fn reached(&self, person: &str, id: &str) -> Option<&StoredFile> {
        let file = self.stored_file(id)?;
        let is_reached = self.is_read_by(person, file) || self.is_given_by(person, file);
        is_reached.then_some(file)
    }

    pub(super) fn still(&self, person: Option<&str>, ids: &[String]) -> Answer<Vec<String>> {
        let person = self.holder(person)?;
        if ids.len() > MAX_PAGE as usize {
            return refused(FaultKind::Invalid, "at most 500 files at once");
        }
        let mut found = Vec::new();
        for id in ids {
            if self.reached(&person, id).is_some() && !found.contains(id) {
                found.push(id.clone());
            }
        }
        Ok(found)
    }

    pub(super) fn changes(
        &mut self,
        person: Option<&str>,
        (cursor, limit): (Option<&str>, u32),
    ) -> Answer<Changes> {
        if self.open {
            return refused(FaultKind::Invalid, "not inside a transaction");
        }
        let person = self.agreed(person)?;
        let current: Vec<Entry> = self.read_of(&person).collect();
        let Some(consent) = self.consents.get_mut(&person) else {
            return refused(FaultKind::Denied, "this person has not agreed");
        };
        let is_known = cursor.is_some_and(|cursor| cursor == consent.cursor.to_string());
        if !is_known {
            consent.told.clear();
        }
        let limit = limit.clamp(1, MAX_PAGE) as usize;
        let mut changed: Vec<Entry> = current
            .iter()
            .filter(|entry| consent.told.get(&entry.id) != Some(&entry.version))
            .cloned()
            .collect();
        let mut gone: Vec<String> = consent
            .told
            .keys()
            .filter(|id| !current.iter().any(|entry| entry.id == **id))
            .cloned()
            .collect();
        let has_more = changed.len() > limit || gone.len() > limit;
        changed.truncate(limit);
        gone.truncate(limit);
        for entry in &changed {
            consent.told.insert(entry.id.clone(), entry.version.clone());
        }
        for id in &gone {
            consent.told.remove(id);
        }
        consent.cursor += 1;
        Ok(Changes {
            changed,
            gone,
            cursor: consent.cursor.to_string(),
            more: has_more,
            anew: cursor.is_some() && !is_known,
        })
    }
}
