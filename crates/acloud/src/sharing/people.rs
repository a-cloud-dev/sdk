use std::panic::Location;

use serde::Serialize;

use super::Resource;
use crate::error::{ErrorKind, at};
use crate::{Error, Result, host};

/// How many the server returns at once.
const PAGE: u32 = 200;

/// More people than this are not read into one list.
const MOST: usize = 5_000;

/// A person, with everything they may do with a thing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct PersonActions {
    /// The id of the person.
    pub person: String,
    pub actions: Vec<String>,
}

impl Resource {
    /// The ids of everyone who may do `action`: the owner, the people it is shared
    /// with and the members of the groups it is shared with.
    ///
    /// Works in a job and an event handler too. Someone who may not see the thing
    /// gets the status 404, as if there was none. More than 5000 people are an
    /// error.
    #[track_caller]
    pub fn people(&self, action: &str) -> Result<Vec<String>> {
        let found = self.everyone(Some(action), Location::caller())?;
        Ok(found.into_iter().map(|one| one.person).collect())
    }

    /// Everyone who may do anything with the thing, as [`people`](Self::people).
    #[track_caller]
    pub fn people_and_actions(&self) -> Result<Vec<PersonActions>> {
        self.everyone(None, Location::caller())
    }

    fn everyone(
        &self,
        action: Option<&str>,
        location: &'static Location<'static>,
    ) -> Result<Vec<PersonActions>> {
        let mut found = Vec::new();
        let mut after: Option<String> = None;
        loop {
            let page = host::people_on(self, action, after.as_deref(), PAGE);
            let (mut people, next) = at(page, location)?;
            found.append(&mut people);
            if found.len() > MOST {
                let message = "more than 5000 people may see this";
                return Err(Error::new(ErrorKind::Limit, message));
            }
            match next {
                Some(next) => after = Some(next),
                None => return Ok(found),
            }
        }
    }
}
