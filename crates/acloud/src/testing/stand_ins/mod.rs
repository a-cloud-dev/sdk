//! Test support: what the services of the server would have been asked to do, and
//! simple stand-ins for what they hold. None of this is how the server decides
//! rights, limits or delivery.

mod services;
mod sharing;

use std::any::Any;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use crate::blobs::Blob;
use crate::directory::{Party, PartyKind};
use crate::fetch::{Content, Request, Response};
use crate::files::{Entry, EntryKind};
use crate::notifications::Notification;
use crate::{Result, Subject, Timestamp, search};

use super::declared::Declared;
pub(super) use services::Local;
pub(crate) use sharing::Sharing;

/// A job waiting to run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueuedJob {
    pub name: String,
    pub input: String,
    pub run_at: Option<Timestamp>,
    pub key: Option<String>,
}

pub(super) struct StoredBlob {
    pub(super) blob: Blob,
    pub(super) bytes: Vec<u8>,
    pub(super) kept: bool,
}

type Effect = Box<dyn FnOnce(&mut StandIns)>;

/// Everything the services hold in a local test. Events, jobs, notifications,
/// search entries and live changes appear once the changes of a request are
/// saved.
#[derive(Default)]
pub struct StandIns {
    /// Published events, name and subject.
    pub events: Vec<(String, Subject)>,
    pub jobs: Vec<QueuedJob>,
    /// Who was told what.
    pub notifications: Vec<(Vec<String>, Notification)>,
    pub search: BTreeMap<String, search::Entry>,
    /// What open pages were told has changed.
    pub changes: Vec<Subject>,
    /// What was sent to other servers.
    pub requests: Vec<Request>,
    pub secrets: BTreeMap<String, String>,
    /// Whom `directory::find` can find.
    pub people: Vec<Party>,
    /// The id of the browser session of the next visit of someone without an
    /// account.
    pub visitor: Option<String>,
    pub(super) attached: Vec<Blob>,
    pub(crate) sharing: Sharing,
    pub(super) declared: Option<Declared>,
    pub(super) peers: BTreeMap<String, Rc<dyn Any>>,
    answers: Vec<(String, Response)>,
    blobs: Vec<StoredBlob>,
    uploads: Vec<(String, String, Vec<u8>)>,
    files: Vec<(Entry, Option<String>, String)>,
    pending: Vec<Effect>,
    open: bool,
}

impl StandIns {
    /// What a request to an address starting with `url` gets back.
    pub fn answer(&mut self, url: &str, status: u16, body: impl Into<Vec<u8>>) {
        let response = Response {
            status,
            headers: Vec::new(),
            content: Content::Bytes(body.into()),
        };
        self.answers.push((url.to_owned(), response));
    }

    pub fn add_person(&mut self, id: &str, name: &str) {
        self.people.push(Party {
            kind: PartyKind::User,
            id: id.to_owned(),
            name: name.to_owned(),
        });
    }

    pub fn add_group(&mut self, id: &str, name: &str, members: &[&str]) {
        self.people.push(Party {
            kind: PartyKind::Group,
            id: id.to_owned(),
            name: name.to_owned(),
        });
        let members = members.iter().map(|member| (*member).to_owned());
        self.sharing.groups.insert(id.to_owned(), members.collect());
    }

    /// Stands in for a function of another plugin, such as `contacts::notify`.
    /// It gets the arguments as a tuple of owned values: `(Vec<i64>, String)`.
    /// Without a stand-in the call answers that the plugin is not there.
    pub fn peer<A: 'static, R: 'static>(
        &mut self,
        name: &str,
        answer: impl Fn(A) -> Result<R> + 'static,
    ) {
        let answer: Box<dyn Fn(A) -> Result<R>> = Box::new(answer);
        self.peers.insert(name.to_owned(), Rc::new(answer));
    }

    /// A file the next visit of a page sends.
    pub fn attach(&mut self, name: &str, media_type: &str, content: &[u8]) -> Blob {
        let blob = self.new_blob(name, media_type, content.to_vec());
        self.attached.push(blob.clone());
        blob
    }

    /// Puts a file into a folder, or into the home folder, and returns its id.
    pub fn add_file(&mut self, folder: Option<&str>, name: &str, content: &[u8]) -> String {
        let blob = self.new_blob(name, "application/octet-stream", content.to_vec());
        let entry = self.new_entry(folder, name, &blob);
        entry.id
    }

    /// The content of a blob, and whether the plugin keeps it.
    pub fn blob(&self, id: &str) -> Option<(&[u8], bool)> {
        let found = self.blobs.iter().find(|stored| stored.blob.id == id)?;
        Some((&found.bytes, found.kept))
    }

    pub(super) fn new_blob(&mut self, name: &str, media_type: &str, bytes: Vec<u8>) -> Blob {
        let blob = Blob {
            id: format!("blob-{}", self.blobs.len() + 1),
            name: name.to_owned(),
            media_type: media_type.to_owned(),
            size: bytes.len() as u64,
        };
        self.blobs.push(StoredBlob {
            blob: blob.clone(),
            bytes,
            kept: false,
        });
        blob
    }

    fn new_entry(&mut self, folder: Option<&str>, name: &str, blob: &Blob) -> Entry {
        let entry = Entry {
            id: format!("file-{}", self.files.len() + 1),
            kind: EntryKind::File,
            name: name.to_owned(),
            media_type: blob.media_type.clone(),
            size: blob.size,
            version: "1".to_owned(),
            changed_at: Timestamp::now(),
            writable: true,
        };
        let folder = folder.map(str::to_owned);
        self.files.push((entry.clone(), folder, blob.id.clone()));
        entry
    }

    fn effect(&mut self, effect: impl FnOnce(&mut Self) + 'static) {
        if self.open {
            self.pending.push(Box::new(effect));
        } else {
            effect(self);
        }
    }

    pub(super) fn begin(&mut self) {
        self.open = true;
    }

    pub(super) fn end(&mut self, saved: bool) {
        self.open = false;
        for effect in std::mem::take(&mut self.pending) {
            if saved {
                effect(self);
            }
        }
    }
}

pub(super) type Shared = Rc<RefCell<StandIns>>;
