//! Tells people something, in the bell and by mail as they have set it.

use std::panic::Location;

use crate::{Result, Subject, db, error::at, host};

/// One notification. The words for `kind` are in the listing of the plugin,
/// with gaps filled by `argument`.
#[derive(serde::Serialize, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Notification {
    pub kind: String,
    /// Who may not see every one of these is left out. Each is a kind with
    /// `#[acloud::resource]` or a file the plugin may read.
    pub about: Vec<Subject>,
    /// The page of the plugin it opens.
    pub path: String,
    pub arguments: Vec<(String, String)>,
    /// A newer one with the same key replaces the older.
    pub key: Option<String>,
}

impl Notification {
    pub fn new(kind: &str, about: impl Into<Subject>, path: impl Into<String>) -> Self {
        Self {
            kind: kind.to_owned(),
            about: vec![about.into()],
            path: path.into(),
            arguments: Vec::new(),
            key: None,
        }
    }

    /// Something else the notification shows, such as the page a task is on.
    pub fn about(mut self, more: impl Into<Subject>) -> Self {
        self.about.push(more.into());
        self
    }

    pub fn argument(mut self, name: &str, value: impl Into<String>) -> Self {
        self.arguments.push((name.to_owned(), value.into()));
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sends it to these users. The answer says how many remain,
    /// because only people who can see what it is about hear of it.
    #[track_caller]
    pub fn send(&self, recipients: &[String]) -> Result<u32> {
        let location = Location::caller();
        db::join(location)?;
        at(host::notify(recipients, self), location)
    }

    /// Sends it to every person who may see what it is about. Fails with status
    /// 429 past 5,000 people. A file is not told to everyone.
    #[track_caller]
    pub fn send_to_everyone(&self) -> Result<u32> {
        self.send(&[EVERYONE.to_owned()])
    }
}

const EVERYONE: &str = "everyone";

/// Takes back what was sent about this.
#[track_caller]
pub fn withdraw(about: impl Into<Subject>) -> Result<()> {
    let location = Location::caller();
    db::join(location)?;
    at(host::withdraw(&about.into()), location)
}
