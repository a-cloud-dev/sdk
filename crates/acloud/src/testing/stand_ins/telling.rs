//! Who can see a subject. Notifications and the search ask here.

use super::StandIns;
use crate::__private::DeclaredResource;
use crate::Subject;
use crate::host::{Answer, Fault, FaultKind};

enum Seen {
    /// The plugin says who may see it.
    Own,
    /// The rights of the address book say it.
    AddressBook,
}

fn seen(kind: &str) -> Answer<Seen> {
    let mut declared = inventory::iter::<DeclaredResource>.into_iter();
    if declared.any(|resource| resource.name == kind) {
        return Ok(Seen::Own);
    }
    match kind {
        "address-book" => Ok(Seen::AddressBook),
        _ => {
            let message = format!("nobody can see `{kind}`: declare the resource");
            Err(Fault::new(FaultKind::Invalid, message))
        }
    }
}

/// An entry or a notification about a kind nobody can see is a mistake.
pub(super) fn require_seen(about: &[Subject]) -> Answer<()> {
    about.iter().try_for_each(|one| seen(&one.kind).map(drop))
}

impl StandIns {
    fn reads(&self, person: &str, id: &str) -> bool {
        let book = self.books.book(id);
        book.and_then(|book| self.role(person, book)).is_some()
    }

    pub(super) fn sees(&self, person: &str, about: &[Subject]) -> Answer<bool> {
        for subject in about {
            let (kind, id) = (&subject.kind, &subject.id);
            let is_seen = match seen(kind)? {
                Seen::Own => self.sharing.has_any(person, kind, id),
                Seen::AddressBook => self.reads(person, id),
            };
            if !is_seen {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Whether the search shows this person the entry: only who can see
    /// everything it is about finds it.
    pub fn finds(&self, person: &str, entry: &str) -> bool {
        let entry = self.search.get(entry);
        entry.is_some_and(|entry| self.sees(person, &entry.about).unwrap_or(false))
    }
}
