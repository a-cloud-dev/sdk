use std::fmt;

use serde::{Deserialize, Serialize};

use crate::db::Table;
use crate::sharing::Resource;

/// What an event, a notification or a search entry is about: a kind of thing and
/// its id. A row or a [`Resource`] can be used wherever one is asked for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subject {
    pub kind: String,
    pub id: String,
}

impl Subject {
    pub fn new(kind: &str, id: impl fmt::Display) -> Self {
        Self {
            kind: kind.to_owned(),
            id: id.to_string(),
        }
    }
}

impl From<&Subject> for Subject {
    fn from(subject: &Subject) -> Self {
        subject.clone()
    }
}

impl From<&Resource> for Subject {
    fn from(resource: &Resource) -> Self {
        Self::new(resource.kind(), resource.id())
    }
}

impl<T: Table> From<&T> for Subject {
    fn from(row: &T) -> Self {
        Self::new(T::NAME, row.key())
    }
}
