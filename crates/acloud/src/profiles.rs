//! Changes the job title and the department of people, for an administrator.
//!
//! An administrator of the cloud has to allow the plugin this, and it works only when
//! an administrator does it: in the handler of a page that changes something, asked at
//! most 5 seconds after a click or Enter on your page. One click counts for one
//! request, which may change many people. It is refused in a `get`, a request your page
//! sends by itself, a job, an event, a tool for assistants and a call from another
//! plugin. Reading is [`directory::positions`](crate::directory::positions).

use std::panic::Location;

use crate::db::before_call;
use crate::directory::in_chunks;
use crate::{Result, error::at, host};

/// What may be changed about a person. What single sign-on delivers may not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Changeable {
    pub title: bool,
    pub department: bool,
}

/// What may be changed about these people, in the same order. `None` for ids nobody
/// has. Everybody but an administrator gets `Denied`.
#[track_caller]
pub fn changeable(people: &[&str]) -> Result<Vec<Option<Changeable>>> {
    in_chunks(people, host::changeable, Location::caller())
}

/// Starts a change of one person. What you do not name stays as it is.
///
/// ```no_run
/// # fn promote() -> acloud::Result<()> {
/// acloud::profiles::change("7").title("Head of sales").department("Sales").save()
/// # }
/// ```
pub fn change(person: &str) -> Change {
    Change {
        person: person.to_owned(),
        title: None,
        department: None,
    }
}

#[derive(Clone, Debug)]
#[must_use = "nothing changes before `save`"]
pub struct Change {
    person: String,
    title: Option<String>,
    department: Option<String>,
}

impl Change {
    /// At most 100 characters. An empty one removes it.
    pub fn title(mut self, title: &str) -> Self {
        self.title = Some(title.to_owned());
        self
    }

    /// At most 100 characters. An empty one removes it.
    pub fn department(mut self, department: &str) -> Self {
        self.department = Some(department.to_owned());
        self
    }

    /// Saves both or neither, at once: it stays even if the request fails later. So
    /// call it before the first change in your own tables, or call
    /// [`db::save`](crate::db::save) first. The audit log of the cloud names your
    /// plugin and the person who did it. What single sign-on delivers is refused as
    /// [`Invalid`](crate::ErrorKind::Invalid).
    #[track_caller]
    pub fn save(self) -> Result<()> {
        let location = Location::caller();
        before_call("profiles::change", location)?;
        let (title, department) = (self.title.as_deref(), self.department.as_deref());
        at(
            host::set_position(&self.person, title, department),
            location,
        )
    }
}
