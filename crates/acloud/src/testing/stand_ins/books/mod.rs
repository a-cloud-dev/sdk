//! Address books in memory, with the rights and limits of the server.

mod card;
mod reading;
mod serve;
mod sharing;
mod writing;

use std::collections::{BTreeMap, BTreeSet};

use crate::collections::{Collection, Key, Object, Role};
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

#[derive(Default)]
pub(super) struct Books {
    all: Vec<Book>,
    revision: u64,
}

impl Books {
    fn next(&mut self) -> u64 {
        self.revision += 1;
        self.revision
    }

    pub(super) fn book(&self, id: &str) -> Option<&Book> {
        self.all.iter().find(|book| book.info.id == id)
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
        mine.map(|(_, _, role)| *role).max()
    }

    /// The collection as the acting person sees it, if they see it at all.
    fn held(&self, id: &str) -> Result<(&Book, Role), Fault> {
        let found = self.books.book(id);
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

fn object(book: &Book, uid: &str, stored: &Stored) -> Object {
    let is_too_large = stored.data.len() > 900 * 1024;
    Object {
        key: Key::new(&book.info.id, uid),
        etag: stored.etag.clone(),
        data: if is_too_large {
            String::new()
        } else {
            stored.data.clone()
        },
    }
}
