//! Who may see a subject, for notifications to everyone and for the search.

use std::collections::BTreeSet;

use super::StandIns;
use super::telling::require_seen;
use crate::Subject;
use crate::host::{Fault, FaultKind};
use crate::subject::FILE;

type Answer<T> = Result<T, Fault>;

const EVERYONE: &str = "everyone";
const MAX_EVERYONE: usize = 5000;

impl StandIns {
    pub(super) fn recipients(&self, to: &[String], about: &[Subject]) -> Answer<Vec<String>> {
        let (files, things): (Vec<_>, Vec<_>) =
            about.iter().cloned().partition(|one| one.kind == FILE);
        require_seen(&things)?;
        if !files.is_empty() {
            return self.who_opens(to, &things, &files);
        }
        if !to.iter().any(|id| id == EVERYONE) {
            return self.who_sees(to, about);
        }
        let people = self.people.iter();
        let people = people.filter(|party| party.kind == crate::directory::PartyKind::User);
        let mut all: BTreeSet<String> = people.map(|party| party.id.clone()).collect();
        all.insert(self.acting.clone());
        let all: Vec<String> = all.into_iter().collect();
        let told = self.who_sees(&all, about)?;
        if told.len() > MAX_EVERYONE {
            let message = "everyone is more than 5000 people here";
            return Err(Fault::new(FaultKind::Limit, message));
        }
        Ok(told)
    }

    fn who_opens(
        &self,
        to: &[String],
        things: &[Subject],
        files: &[Subject],
    ) -> Answer<Vec<String>> {
        if to.iter().any(|id| id == EVERYONE) {
            let message = "name the people who hear of a file";
            return Err(Fault::new(FaultKind::Invalid, message));
        }
        files
            .iter()
            .try_for_each(|one| self.file(&one.id).map(drop))?;
        let mut told = self.who_sees(to, things)?;
        told.retain(|person| files.iter().all(|one| self.opens(person, &one.id)));
        Ok(told)
    }

    fn who_sees(&self, people: &[String], about: &[Subject]) -> Answer<Vec<String>> {
        let mut told = Vec::new();
        for person in people {
            if self.sees(person, about)? {
                told.push(person.clone());
            }
        }
        Ok(told)
    }
}
