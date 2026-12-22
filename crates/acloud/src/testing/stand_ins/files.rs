//! Files with an owner and shares, kept in memory. A share of a folder holds
//! for what is inside it.

use super::{StandIns, StoredFile};
use crate::Timestamp;
use crate::blobs::Blob;
use crate::files::{Entry, EntryKind};
use crate::sharing::Grantee;

/// The user a `TestApp` starts with.
const FIRST_USER: &str = "1";

const MAX_DEPTH: usize = 32;

impl StandIns {
    /// Puts a file into a folder, or into the home folder, and returns its id.
    /// It belongs to the owner of the folder, or to the first user, `"1"`.
    pub fn add_file(&mut self, folder: Option<&str>, name: &str, content: &[u8]) -> String {
        let blob = self.new_blob(name, "application/octet-stream", content.to_vec());
        let owner = self.owner_of(folder, FIRST_USER);
        let entry = self.new_entry(EntryKind::File, folder, name, (&blob, owner));
        entry.id
    }

    /// Makes a folder, in another one or in the home folder.
    pub fn add_folder(&mut self, folder: Option<&str>, name: &str) -> String {
        let blob = self.new_blob(name, "inode/directory", Vec::new());
        let owner = self.owner_of(folder, FIRST_USER);
        let entry = self.new_entry(EntryKind::Folder, folder, name, (&blob, owner));
        entry.id
    }

    /// Makes a file or folder belong to this user.
    pub fn give_file(&mut self, id: &str, owner: &str) {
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
    }

    pub(super) fn owner_of(&self, folder: Option<&str>, otherwise: &str) -> String {
        let found = folder.and_then(|id| self.stored_file(id));
        found.map_or_else(|| otherwise.to_owned(), |file| file.owner.clone())
    }

    pub(super) fn stored_file(&self, id: &str) -> Option<&StoredFile> {
        self.files.iter().find(|file| file.entry.id == id)
    }

    /// `None` if this person cannot see it, else whether they may change it.
    pub(super) fn access(&self, person: &str, file: &StoredFile) -> Option<bool> {
        let mut at = Some(file);
        let mut found = None;
        for _ in 0..MAX_DEPTH {
            let Some(current) = at else { break };
            if current.owner == person {
                return Some(true);
            }
            let mine = current.shares.iter();
            let mine = mine.filter(|(grantee, _)| self.sharing.holds(person, grantee));
            for (_, writable) in mine {
                found = Some(found.unwrap_or(false) || *writable);
            }
            at = current
                .folder
                .as_deref()
                .and_then(|id| self.stored_file(id));
        }
        found
    }

    /// The entry as this person sees it.
    pub(super) fn seen(&self, person: &str, file: &StoredFile) -> Option<Entry> {
        let writable = self.access(person, file)?;
        Some(Entry {
            writable,
            ..file.entry.clone()
        })
    }

    /// Whether the entry stands in this folder of the person. Their home also
    /// holds what others shared with them.
    pub(super) fn is_in(&self, person: &str, folder: Option<&str>, file: &StoredFile) -> bool {
        if let Some(folder) = folder {
            return file.folder.as_deref() == Some(folder);
        }
        let parent = file.folder.as_deref().and_then(|id| self.stored_file(id));
        match parent {
            Some(parent) => self.access(person, parent).is_none(),
            None => true,
        }
    }

    pub(super) fn new_entry(
        &mut self,
        kind: EntryKind,
        folder: Option<&str>,
        name: &str,
        (blob, owner): (&Blob, String),
    ) -> Entry {
        let entry = Entry {
            id: format!("file-{}", self.files.len() + 1),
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
            shares: Vec::new(),
        });
        entry
    }
}
