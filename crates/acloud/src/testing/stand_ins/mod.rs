//! Test support: what the services of the server would have been asked to do, and
//! simple stand-ins for what they hold. None of this is how the server decides
//! rights, limits or delivery.

mod accounts;
mod blobs;
mod connections;
mod farewells;
mod files;
mod finding;
pub(super) mod limits;
mod live;
mod mail;
mod outside;
mod outward;
mod package;
mod pictures;
mod profiles;
mod reading;
mod seen;
mod services;
mod sharing;
mod signing_in;
mod sizes;
mod telling;
mod versions;
mod watch;

use std::any::Any;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use crate::blobs::Blob;
use crate::directory::{Party, PartyKind};
use crate::fetch::{Content, Reply, Request};
use crate::files::Entry;
use crate::host::Answer;
use crate::notifications::Notification;
use crate::sharing::Grantee;
use crate::{Result, Subject, Timestamp, search};

use super::declared::Declared;
pub(super) use accounts::Accounts;
pub(super) use connections::{Asked, Network};
pub use farewells::LeftThing;
pub(super) use limits::asked_people;
pub use mail::TestMail;
pub use outward::{Certificate, TestNames};
pub(super) use services::Local;
pub(crate) use sharing::Sharing;

/// A job waiting to run.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct QueuedJob {
    pub name: String,
    pub input: String,
    pub run_at: Option<Timestamp>,
    pub key: Option<String>,
    pub(super) by_assistant: bool,
}

pub(super) struct StoredBlob {
    pub(super) blob: Blob,
    pub(super) bytes: Vec<u8>,
    pub(super) kept: bool,
    borrowed: bool,
    call: u64,
}

struct StoredFile {
    entry: Entry,
    folder: Option<String>,
    blob: String,
    owner: String,
    older: Vec<String>,
    running: Option<(String, Timestamp)>,
    shares: Vec<(Grantee, bool)>,
    preview: Option<(String, Vec<u8>)>,
}

type Secrets = (BTreeMap<String, String>, BTreeMap<String, Kept>);

/// The one server a key may be sent to, and the person it belongs to.
#[derive(Clone, Default)]
struct Kept {
    server: String,
    person: Option<String>,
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
    /// Open webhooks: name and what each is about, with its address and secret.
    pub webhooks: BTreeMap<(String, String), (String, String)>,
    keys_made: u64,
    hooks_opened: u32,
    secret_servers: BTreeMap<String, Kept>,
    servers: BTreeMap<String, Vec<(String, u16)>>,
    kept_secrets: Option<Secrets>,
    pub(super) asked: u32,
    pub mail: TestMail,
    pub names: TestNames,
    /// Whom `directory::find` can find.
    pub people: Vec<Party>,
    pub(super) accounts: Accounts,
    pub(super) farewells: farewells::Farewells,
    /// The id of the browser session of the next visit of someone without an
    /// account.
    pub visitor: Option<String>,
    pub(super) attached: Vec<Blob>,
    pub(crate) sharing: Sharing,
    rooms: BTreeMap<(String, String), live::Room>,
    guards: BTreeMap<(String, String), live::Guard>,
    pub(super) declared: Option<Declared>,
    /// The name of the plugin, which stands in the addresses it sends.
    pub(super) plugin: String,
    pub(super) peers: BTreeMap<String, Rc<dyn Any>>,
    answers: Vec<(String, Reply)>,
    blobs: Vec<StoredBlob>,
    call: u64,
    uploads: Vec<(String, String, Vec<u8>)>,
    files: Vec<StoredFile>,
    given: Vec<files::Given>,
    consents: BTreeMap<String, reading::Consent>,
    told: Vec<watch::Told>,
    made_files: u32,
    pub(super) opened: u32,
    pub(super) background: bool,
    /// The person does it on a page of the plugin, in a request that changes something.
    pub(super) is_by_hand: bool,
    /// Another plugin is asking.
    pub(super) is_called: bool,
    pub(super) asker: Asker,
    pub(super) network: Network,
    /// Who the plugin is asking for.
    pub(super) acting: String,
    pub(super) acting_name: String,
    pending: Vec<(usize, Effect)>,
    marks: Vec<(usize, Secrets)>,
    open: bool,
}

/// Calls the cloud treats unlike those of a person or a job.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Asker {
    #[default]
    Usual,
    Assistant,
    Webhook,
}

impl StandIns {
    /// What a request to an address starting with `url` gets back.
    pub fn answer(&mut self, url: &str, status: u16, body: impl Into<Vec<u8>>) {
        let response = Reply {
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

    /// The content of a blob, and whether the plugin keeps it.
    pub fn blob(&self, id: &str) -> Option<(&[u8], bool)> {
        let found = self.blobs.iter().find(|stored| stored.blob.id == id)?;
        Some((&found.bytes, found.kept))
    }

    /// Outside a transaction the effect happens at once. Inside one it waits,
    /// and there is only so much room for what waits.
    fn effect(&mut self, bytes: usize, effect: impl FnOnce(&mut Self) + 'static) -> Answer<()> {
        if !self.open {
            effect(self);
            return Ok(());
        }
        let held: usize = self.pending.iter().map(|(size, _)| size).sum();
        limits::room(self.pending.len(), held + bytes)?;
        self.pending.push((bytes, Box::new(effect)));
        Ok(())
    }

    pub(super) fn begin(&mut self) {
        self.open = true;
        self.kept_secrets = Some((self.secrets.clone(), self.secret_servers.clone()));
    }

    pub(super) fn mark(&mut self) {
        let secrets = (self.secrets.clone(), self.secret_servers.clone());
        self.marks.push((self.pending.len(), secrets));
    }

    pub(super) fn unmark(&mut self, kept: bool) {
        let Some((waiting, secrets)) = self.marks.pop() else {
            return;
        };
        if !kept {
            self.pending.truncate(waiting);
            (self.secrets, self.secret_servers) = secrets;
        }
    }

    pub(super) fn end(&mut self, saved: bool) {
        self.open = false;
        self.marks.clear();
        if let Some(kept) = self.kept_secrets.take().filter(|_| !saved) {
            (self.secrets, self.secret_servers) = kept;
        }
        for (_, effect) in std::mem::take(&mut self.pending) {
            if saved {
                effect(self);
            }
        }
    }
}

pub(super) type Shared = Rc<RefCell<StandIns>>;
