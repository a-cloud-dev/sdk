//! Files with an owner and shares, and what people gave the plugin, kept in
//! memory. A share or gift of a folder holds for what is inside it.

use super::{Asker, StandIns, StoredFile, limits, pictures};
use crate::Timestamp;
use crate::blobs::Blob;
use crate::files::{Entry, EntryKind, FolderGrant, Grants, Keep, Listing};
use crate::host::{Fault, FaultKind};
use crate::sharing::Grantee;

type Answer<T> = Result<T, Fault>;

/// The user a `TestApp` starts with.
const FIRST_USER: &str = "1";

const MAX_DEPTH: usize = 32;
const MAX_PAGE: u32 = 200;
const MAX_OPENED_PER_CALL: u32 = 64;
const MAX_OPEN_SIZE: u64 = 256 * 1024 * 1024;

pub(super) struct Given {
    person: String,
    pub(super) id: String,
    writable: bool,
    since: Timestamp,
}

struct Reach<'a> {
    given: &'a Given,
    writable: bool,
}

fn fault<T>(kind: FaultKind, message: &str) -> Answer<T> {
    Err(Fault::new(kind, message))
}

fn missing<T>() -> Answer<T> {
    fault(FaultKind::NotFound, "there is no such file")
}

fn read_only<T>() -> Answer<T> {
    fault(FaultKind::Denied, "this was not given for changes")
}

fn media_of(name: &str) -> &'static str {
    let ending = name.rsplit_once('.').map(|(_, ending)| ending);
    match ending {
        Some("pdf") => "application/pdf",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("png") => "image/png",
        Some("mp4") => "video/mp4",
        _ => "application/octet-stream",
    }
}

fn page<T>(mut found: Vec<T>, limit: u32, cursor: impl Fn(&T) -> &str) -> (Vec<T>, Option<String>) {
    let limit = limit.clamp(1, MAX_PAGE) as usize;
    let more = found.len() > limit;
    found.truncate(limit);
    let next = found.last().filter(|_| more);
    let next = next.map(|last| cursor(last).to_owned());
    (found, next)
}

impl StandIns {
    /// Puts a file into a folder, or into the home folder, and returns its id.
    /// It belongs to the owner of the folder, or to the first user, `"1"`. The
    /// plugin sees it once it is given.
    pub fn add_file(&mut self, folder: Option<&str>, name: &str, content: &[u8]) -> String {
        let blob = self.new_blob(name, media_of(name), content.to_vec());
        let owner = self.owner_of(folder, FIRST_USER);
        let made = self.new_entry(EntryKind::File, folder, name, (&blob, owner));
        self.noticed(&made.id);
        made.id
    }

    /// Makes a folder, in another one or in the home folder.
    pub fn add_folder(&mut self, folder: Option<&str>, name: &str) -> String {
        let blob = self.new_blob(name, "httpd/unix-directory", Vec::new());
        let owner = self.owner_of(folder, FIRST_USER);
        let made = self.new_entry(EntryKind::Folder, folder, name, (&blob, owner));
        self.noticed(&made.id);
        made.id
    }

    /// What a person does in the file picker: hands a file or folder to the
    /// plugin, for changes too if `writable`.
    pub fn give_file(&mut self, person: &str, id: &str, writable: bool) {
        self.forget_gift(person, id);
        self.given.push(Given {
            person: person.to_owned(),
            id: id.to_owned(),
            writable,
            since: Timestamp::now(),
        });
    }

    /// The person takes their choice back.
    pub fn take_back_file(&mut self, person: &str, id: &str) {
        if self.forget_gift(person, id) && !self.given.iter().any(|given| given.id == id) {
            self.withdrawn(id);
        }
    }

    fn forget_gift(&mut self, person: &str, id: &str) -> bool {
        let before = self.given.len();
        self.given
            .retain(|given| given.person != person || given.id != id);
        self.given.len() < before
    }

    /// Makes a file or folder belong to this user.
    pub fn set_owner(&mut self, id: &str, owner: &str) {
        if let Some(found) = self.files.iter_mut().find(|file| file.entry.id == id) {
            found.owner = owner.to_owned();
        }
    }

    /// Lets others see a file or folder, and change it if `writable`. A new
    /// share for the same user or group replaces the old one.
    pub fn share_file(&mut self, id: &str, with: Grantee, writable: bool) {
        if let Some(found) = self.files.iter_mut().find(|file| file.entry.id == id) {
            found.shares.retain(|(grantee, _)| grantee != &with);
            found.shares.push((with, writable));
        }
        self.tell_readers(id);
    }

    pub(crate) fn begin_call(&mut self) {
        self.opened = 0;
        self.asked = 0;
        self.background = false;
        self.is_by_hand = false;
        self.begin_blobs();
    }

    fn owner_of(&self, folder: Option<&str>, otherwise: &str) -> String {
        let found = folder.and_then(|id| self.stored_file(id));
        found.map_or_else(|| otherwise.to_owned(), |file| file.owner.clone())
    }

    pub(super) fn stored_file(&self, id: &str) -> Option<&StoredFile> {
        self.files.iter().find(|file| file.entry.id == id)
    }

    pub(super) fn lineage<'a>(
        &'a self,
        file: &'a StoredFile,
    ) -> impl Iterator<Item = &'a StoredFile> {
        let parent = |file: &&'a StoredFile| {
            let folder = file.folder.as_deref();
            folder.and_then(|id| self.stored_file(id))
        };
        std::iter::successors(Some(file), parent).take(MAX_DEPTH)
    }

    /// `None` if this person cannot see it, else whether they may change it.
    fn rights(&self, person: &str, file: &StoredFile) -> Option<bool> {
        let mut found = None;
        for current in self.lineage(file) {
            if current.owner == person {
                return Some(true);
            }
            let mine = current.shares.iter();
            let mine = mine.filter(|(grantee, _)| self.sharing.holds(person, grantee));
            for (_, writable) in mine {
                found = Some(found.unwrap_or(false) || *writable);
            }
        }
        found
    }

    pub(super) fn opens(&self, person: &str, id: &str) -> bool {
        let file = self.stored_file(id);
        file.is_some_and(|file| self.rights(person, file).is_some())
    }

    fn reach(&self, file: &StoredFile) -> Option<Reach<'_>> {
        let mut found = None;
        for given in &self.given {
            let Some(root) = self.lineage(file).find(|at| at.entry.id == given.id) else {
                continue;
            };
            if self.background && !root.entry.is_folder() {
                continue;
            }
            let Some(root_writable) = self.rights(&given.person, root) else {
                continue;
            };
            if self.rights(&given.person, file).is_none() {
                continue;
            }
            let acting = match self.background {
                true => None,
                false => Some(self.rights(&self.acting, file)?),
            };
            let writable = given.writable && root_writable && acting == Some(true);
            if writable {
                return Some(Reach { given, writable });
            }
            found = found.or(Some(Reach { given, writable }));
        }
        found
    }

    pub(super) fn is_given_by(&self, person: &str, file: &StoredFile) -> bool {
        let is_under = |given: &Given| self.lineage(file).any(|at| at.entry.id == given.id);
        let mine = |given: &&Given| given.person == person && is_under(given);
        self.given.iter().any(|given| mine(&given)) && self.opens(person, &file.entry.id)
    }

    fn entry_of(&self, file: &StoredFile) -> Option<Entry> {
        let is_person = !self.background && self.asker != Asker::Assistant;
        let by_consent = is_person && self.is_read_by(&self.acting, file);
        let writable = match self.reach(file) {
            Some(reach) => reach.writable,
            None if by_consent => false,
            None => return None,
        };
        Some(Entry {
            writable,
            ..file.entry.clone()
        })
    }

    pub(super) fn file(&self, id: &str) -> Answer<Entry> {
        let found = self.stored_file(id);
        found
            .and_then(|file| self.entry_of(file))
            .map_or_else(missing, Ok)
    }

    fn roots(&self) -> impl Iterator<Item = &StoredFile> {
        let given = |file: &&StoredFile| self.given.iter().any(|g| g.id == file.entry.id);
        self.files.iter().filter(given)
    }

    pub(super) fn file_children(
        &self,
        folder: Option<&str>,
        (after, limit): (Option<&str>, u32),
    ) -> Answer<Listing> {
        let Some(folder) = folder else {
            let mut found: Vec<Entry> = self.roots().filter_map(|f| self.entry_of(f)).collect();
            let start = found.iter().position(|e| Some(e.id.as_str()) == after);
            found.drain(..start.map_or(0, |at| at + 1));
            let (entries, next) = page(found, limit, |entry| &entry.id);
            return Ok(Listing { entries, next });
        };
        if !self.file(folder)?.is_folder() {
            return fault(FaultKind::Invalid, "not a folder");
        }
        let inside = self.files.iter();
        let inside = inside.filter(|file| file.folder.as_deref() == Some(folder));
        let mut found: Vec<Entry> = inside.filter_map(|file| self.entry_of(file)).collect();
        found.sort_by(|a, b| a.name.cmp(&b.name));
        found.retain(|entry| after.is_none_or(|after| entry.name.as_str() > after));
        let (entries, next) = page(found, limit, |entry| &entry.name);
        Ok(Listing { entries, next })
    }

    pub(super) fn file_granted(&self, after: Option<&str>, limit: u32) -> Grants {
        let folders = self.roots().filter(|file| file.entry.is_folder());
        let mut found: Vec<FolderGrant> = folders
            .filter_map(|file| {
                let reach = self.reach(file)?;
                Some(FolderGrant {
                    folder: self.entry_of(file)?,
                    person: reach.given.person.clone(),
                    since: reach.given.since,
                })
            })
            .collect();
        let start = found
            .iter()
            .position(|g| Some(g.folder.id.as_str()) == after);
        found.drain(..start.map_or(0, |at| at + 1));
        let (grants, next) = page(found, limit, |grant| &grant.folder.id);
        Grants { grants, next }
    }

    pub(super) fn open_file(&mut self, id: &str) -> Answer<Blob> {
        let entry = self.file(id)?;
        if entry.is_folder() {
            return fault(FaultKind::Invalid, "a folder has no content");
        }
        if entry.size > MAX_OPEN_SIZE {
            return fault(FaultKind::Limit, "a file opens up to 256 MiB");
        }
        if self.opened >= MAX_OPENED_PER_CALL {
            return fault(FaultKind::Limit, "64 files in one call");
        }
        self.opened += 1;
        let blob = self.stored_file(id).map(|file| file.blob.clone());
        blob.map_or_else(missing, |blob| self.lend(&blob))
    }

    fn writing(&self) -> Answer<()> {
        if self.open {
            fault(FaultKind::Invalid, "not inside a transaction")
        } else if self.background {
            read_only()
        } else {
            Ok(())
        }
    }

    fn content(&self, id: &str) -> Answer<Blob> {
        self.own_blob(id).map(|held| held.blob.clone())
    }

    pub(super) fn create_file(&mut self, folder: &str, name: &str, blob: &str) -> Answer<Entry> {
        self.writing()?;
        limits::file_name(name)?;
        let into = self.file(folder)?;
        if !into.is_folder() || !into.writable {
            return read_only();
        }
        let content = self.content(blob)?;
        let taken =
            |file: &StoredFile| file.folder.as_deref() == Some(folder) && file.entry.name == name;
        if self.files.iter().any(taken) {
            return fault(FaultKind::Conflict, "the name is taken");
        }
        let owner = self.owner_of(Some(folder), &self.acting);
        let made = self.new_entry(EntryKind::File, Some(folder), name, (&content, owner));
        self.noticed(&made.id);
        Ok(made)
    }

    pub(super) fn replace_file(
        &mut self,
        id: &str,
        blob: &str,
        (version, keep): (&str, Keep),
    ) -> Answer<Entry> {
        self.writing()?;
        let found = self.file(id)?;
        if found.is_folder() || !found.writable {
            return read_only();
        }
        let content = self.content(blob)?;
        let running = (keep == Keep::Running).then(|| (self.acting.clone(), Timestamp::now()));
        let Some(file) = self.files.iter_mut().find(|file| file.entry.id == id) else {
            return missing();
        };
        if file.entry.version != version {
            return fault(FaultKind::Conflict, "the version changed");
        }
        let saved = file.save(content, running);
        self.noticed(id);
        Ok(saved)
    }

    pub(super) fn set_file_preview(
        &mut self,
        id: &str,
        picture: &str,
        version: &str,
    ) -> Answer<()> {
        self.writing()?;
        let found = self.file(id)?;
        if found.is_folder() || !found.writable {
            return read_only();
        }
        if found.version != version {
            return fault(FaultKind::Conflict, "the version changed");
        }
        let bytes = pictures::checked(&self.own_blob(picture)?.bytes)?.to_vec();
        if let Some(file) = self.files.iter_mut().find(|file| file.entry.id == id) {
            file.preview = Some((found.version, bytes));
        }
        Ok(())
    }

    /// The picture a plugin gave this file, as long as the file has not changed.
    pub fn preview(&self, id: &str) -> Option<&[u8]> {
        let file = self.stored_file(id)?;
        let (version, picture) = file.preview.as_ref()?;
        (version == &file.entry.version).then_some(picture.as_slice())
    }

    fn new_entry(
        &mut self,
        kind: EntryKind,
        folder: Option<&str>,
        name: &str,
        (blob, owner): (&Blob, String),
    ) -> Entry {
        self.made_files += 1;
        let entry = Entry {
            id: format!("file-{}", self.made_files),
            kind,
            name: name.to_owned(),
            media_type: blob.media_type.clone(),
            size: blob.size,
            version: "1".to_owned(),
            changed_at: Timestamp::now(),
            writable: true,
        };
        self.files.push(StoredFile {
            entry: entry.clone(),
            folder: folder.map(str::to_owned),
            blob: blob.id.clone(),
            owner,
            older: Vec::new(),
            running: None,
            shares: Vec::new(),
            preview: None,
        });
        entry
    }
}
