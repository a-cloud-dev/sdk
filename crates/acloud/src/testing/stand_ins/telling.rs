//! Who hears a notification and who finds an entry of the search: only people
//! who can see what it is about.

use super::StandIns;
use crate::__private::DeclaredResource;
use crate::Subject;
use crate::collections::{Kind, Role};
use crate::host::{Answer, Fault, FaultKind};

enum Seen {
    /// The plugin says who may see it.
    Own,
    /// The rights of the calendar or address book say it.
    Collection(Kind),
}

fn seen(kind: &str) -> Answer<Seen> {
    let mut declared = inventory::iter::<DeclaredResource>.into_iter();
    if declared.any(|resource| resource.name == kind) {
        return Ok(Seen::Own);
    }
    match kind {
        "calendar" => Ok(Seen::Collection(Kind::Calendar)),
        "address-book" => Ok(Seen::Collection(Kind::AddressBook)),
        _ => {
            let message = format!("nobody can see `{kind}`: declare the resource");
            Err(Fault::new(FaultKind::Invalid, message))
        }
    }
}

impl StandIns {
    fn reads(&self, person: &str, kind: Kind, id: &str) -> bool {
        let book = self.calendars.book(id);
        let book = book.filter(|book| book.info.kind == kind);
        book.and_then(|book| self.role(person, book))
            .is_some_and(|role| role >= Role::View)
    }

    fn sees(&self, person: &str, about: &[Subject]) -> Answer<bool> {
        for Subject { kind, id } in about {
            let is_seen = match seen(kind)? {
                Seen::Own => self.sharing.sees(person, kind, id),
                Seen::Collection(kind) => self.reads(person, kind, id),
            };
            if !is_seen {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(super) fn who_may_be_told(
        &self,
        about: &[Subject],
        people: &[String],
    ) -> Answer<Vec<String>> {
        about.iter().try_for_each(|one| seen(&one.kind).map(drop))?;
        let mut told = Vec::new();
        for person in people {
            if self.sees(person, about)? {
                told.push(person.clone());
            }
        }
        Ok(told)
    }

    /// Whether the search shows this person the entry: only who can see
    /// everything it is about finds it.
    pub fn finds(&self, person: &str, entry: &str) -> bool {
        let entry = self.search.get(entry);
        entry.is_some_and(|entry| self.sees(person, &entry.about).unwrap_or(false))
    }
}
