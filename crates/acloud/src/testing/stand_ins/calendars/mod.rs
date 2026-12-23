//! Calendars and address books in memory. They follow the rights and limits of
//! the server, but repeating events appear only once and times are read as UTC.

mod people;
mod reading;
mod serve;
mod text;
mod writing;

use std::collections::{BTreeMap, BTreeSet};

use crate::Timestamp;
use crate::collections::scheduling::Busy;
use crate::collections::{Collection, Key, Kind, Object, Role};
use crate::host::{Fault, FaultKind};
use crate::sharing::Grantee;

use super::StandIns;

#[derive(Clone)]
struct Stored {
    etag: String,
    data: String,
    revision: u64,
}

#[derive(Clone)]
pub(super) struct Book {
    pub(super) info: Collection,
    owner: String,
    shares: Vec<(u64, Grantee, Role)>,
    left: BTreeSet<String>,
    objects: BTreeMap<String, Stored>,
    removed: BTreeMap<String, u64>,
}

/// What the calendar stand-in holds, under `stand_ins().calendars`.
#[derive(Default)]
pub struct TestCalendars {
    books: Vec<Book>,
    revision: u64,
    invitations: Vec<(String, Key, String)>,
    busy: BTreeMap<String, Vec<Busy>>,
    quiet: BTreeSet<Key>,
}

impl TestCalendars {
    /// Whether the object was last saved with `Batch::quietly`.
    pub fn was_quiet(&self, key: &Key) -> bool {
        self.quiet.contains(key)
    }

    /// Somebody invited `person` to the event with this key.
    pub fn invite(&mut self, person: &str, key: &Key, organizer: &str) {
        let entry = (person.to_owned(), key.clone(), organizer.to_owned());
        self.invitations.push(entry);
    }

    /// `person` is taken between these two times.
    pub fn busy(&mut self, person: &str, start: Timestamp, end: Timestamp) {
        let span = Busy {
            start,
            end,
            tentative: false,
        };
        self.busy.entry(person.to_owned()).or_default().push(span);
    }

    fn next(&mut self) -> u64 {
        self.revision += 1;
        self.revision
    }

    pub(super) fn book(&self, id: &str) -> Option<&Book> {
        self.books.iter().find(|book| book.info.id == id)
    }
}

fn fault<T>(kind: FaultKind, message: &str) -> Result<T, Fault> {
    Err(Fault::new(kind, message))
}

impl StandIns {
    pub(super) fn role(&self, person: &str, book: &Book) -> Option<Role> {
        if book.owner == person {
            return Some(Role::Owner);
        }
        if book.left.contains(person) {
            return None;
        }
        let shares = book.shares.iter();
        let mine = shares.filter(|(_, grantee, _)| self.sharing.holds(person, grantee));
        let role = mine.map(|(_, _, role)| *role).max()?;
        let is_hidden = role == Role::Busy && book.info.kind == Kind::AddressBook;
        (!is_hidden).then_some(role)
    }

    /// The collection as the acting person sees it, if they see it at all.
    fn held(&self, id: &str) -> Result<(&Book, Role), Fault> {
        let found = self.calendars.book(id);
        let found = found.and_then(|book| Some((book, self.role(&self.acting, book)?)));
        match found {
            Some(found) => Ok(found),
            None => fault(FaultKind::NotFound, ""),
        }
    }

    /// The collection, if the acting person has at least this role in it.
    fn held_as(&self, id: &str, needed: Role) -> Result<&Book, Fault> {
        let (book, role) = self.held(id)?;
        if role >= needed {
            Ok(book)
        } else {
            fault(FaultKind::Denied, "")
        }
    }

    /// The server reminds only people who may change the calendar.
    pub(in crate::testing) fn is_reminded(&self, person: &str, key: &Key) -> Result<(), Fault> {
        let book = self.calendars.book(&key.collection);
        match book.and_then(|book| self.role(person, book)) {
            Some(role) if role >= Role::Edit => Ok(()),
            Some(_) => fault(FaultKind::Denied, "only who may change it is reminded"),
            None => fault(FaultKind::NotFound, ""),
        }
    }

    fn shown(&self, book: &Book, role: Role) -> Collection {
        let person = self.people.iter().find(|party| party.id == book.owner);
        Collection {
            role,
            owner: book.owner.clone(),
            owner_name: person.map_or_else(String::new, |party| party.name.clone()),
            token: token(book),
            ..book.info.clone()
        }
    }
}

fn token(book: &Book) -> String {
    let changed = book.objects.values().map(|stored| stored.revision);
    let last = changed.chain(book.removed.values().copied()).max();
    format!("t{}", last.unwrap_or(0))
}

fn object(book: &Book, role: Role, uid: &str, stored: &Stored) -> Object {
    let masked = role == Role::Busy;
    let is_too_large = stored.data.len() > 900 * 1024;
    Object {
        key: Key::new(&book.info.id, uid),
        etag: stored.etag.clone(),
        component: text::component(&stored.data),
        data: if masked || is_too_large {
            String::new()
        } else {
            stored.data.clone()
        },
        masked,
    }
}
