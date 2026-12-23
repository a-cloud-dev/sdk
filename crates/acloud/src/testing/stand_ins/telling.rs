//! Who hears a notification: only people who can see what it is about.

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

    pub(super) fn who_may_be_told(
        &self,
        about: &[Subject],
        people: &[String],
    ) -> Answer<Vec<String>> {
        let mut told = people.to_vec();
        for subject in about {
            let (kind, id) = (&subject.kind, &subject.id);
            match seen(kind)? {
                Seen::Own => told.retain(|person| self.sharing.sees(person, kind, id)),
                Seen::Collection(kind) => told.retain(|person| self.reads(person, kind, id)),
            }
        }
        Ok(told)
    }
}
