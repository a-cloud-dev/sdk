use std::collections::BTreeSet;

use super::{Book, Stored, fault, text};
use crate::collections::{Applied, Collection, Details, Key, Kind, Operation, Role, Written};
use crate::host::{Fault, FaultKind};
use crate::testing::stand_ins::StandIns;

const MAX_OPERATIONS: usize = 200;
const MAX_COLLECTIONS: usize = 100;
const MAX_OBJECT_BYTES: usize = 1024 * 1024;

fn changed<T>() -> Result<T, Fault> {
    fault(FaultKind::Conflict, "changed")
}

fn require_name(details: &Details) -> Result<(), Fault> {
    if details.name.trim().is_empty() {
        return fault(FaultKind::Invalid, "a name is needed");
    }
    Ok(())
}

impl StandIns {
    pub(super) fn add_book(&mut self, kind: Kind, details: &Details, is_default: bool) -> String {
        let id = format!("c{}", self.calendars.next());
        let components = match kind {
            Kind::Calendar => vec!["VEVENT".to_owned(), "VTODO".to_owned()],
            Kind::AddressBook => Vec::new(),
        };
        let info = Collection {
            id: id.clone(),
            kind,
            name: details.name.clone(),
            description: details.description.clone(),
            color: details.color.clone(),
            timezone: details.timezone.clone(),
            components,
            role: Role::Owner,
            owner: String::new(),
            owner_name: String::new(),
            is_default,
            token: String::new(),
        };
        self.calendars.books.push(Book {
            info,
            owner: self.acting.clone(),
            shares: Vec::new(),
            left: BTreeSet::new(),
            objects: Default::default(),
            removed: Default::default(),
        });
        id
    }

    pub(super) fn create_book(&mut self, kind: Kind, details: &Details) -> Result<String, Fault> {
        require_name(details)?;
        let books = self.calendars.books.iter();
        let own = books.filter(|book| book.owner == self.acting && book.info.kind == kind);
        if own.count() >= MAX_COLLECTIONS {
            return fault(FaultKind::Limit, "the collection is full");
        }
        Ok(self.add_book(kind, details, false))
    }

    pub(super) fn update_book(&mut self, id: &str, details: &Details) -> Result<(), Fault> {
        require_name(details)?;
        self.held_as(id, Role::Manage)?;
        for book in &mut self.calendars.books {
            if book.info.id == id {
                book.info.name = details.name.clone();
                book.info.description = details.description.clone();
                book.info.color = details.color.clone();
                book.info.timezone = details.timezone.clone();
            }
        }
        Ok(())
    }

    /// All of the operations or none.
    pub(super) fn apply(
        &mut self,
        operations: &[Operation],
        quietly: bool,
    ) -> Result<Applied, Fault> {
        if operations.len() > MAX_OPERATIONS {
            return fault(FaultKind::Limit, "at most 200 operations");
        }
        let before = self.calendars.books.clone();
        let mut applied = Applied::default();
        for operation in operations {
            match self.operate(operation) {
                Ok(written) => applied.items.push(written),
                Err(refused) => {
                    self.calendars.books = before;
                    return Err(refused);
                }
            }
        }
        for written in &applied.items {
            if quietly {
                self.calendars.quiet.insert(written.key.clone());
            } else {
                self.calendars.quiet.remove(&written.key);
            }
        }
        Ok(applied)
    }

    fn operate(&mut self, operation: &Operation) -> Result<Written, Fault> {
        match operation {
            Operation::Put { key, data, etag } => self.put(key, data, etag.as_deref()),
            Operation::Remove { key, etag } => {
                self.remove(key, etag)?;
                Ok(Written {
                    key: key.clone(),
                    etag: None,
                })
            }
            Operation::Move { key, etag, target } => self.move_to(key, etag, target),
        }
    }

    fn current(&self, key: &Key, etag: Option<&str>) -> Result<(), Fault> {
        let book = self.held_as(&key.collection, Role::Edit)?;
        let found = book
            .objects
            .get(&key.uid)
            .map(|stored| stored.etag.as_str());
        if found == etag { Ok(()) } else { changed() }
    }

    fn store(&mut self, key: &Key, data: &str) -> Written {
        let revision = self.calendars.next();
        let etag = format!("e{revision}");
        let stored = Stored {
            etag: etag.clone(),
            data: data.to_owned(),
            revision,
        };
        for book in &mut self.calendars.books {
            if book.info.id == key.collection {
                book.removed.remove(&key.uid);
                book.objects.insert(key.uid.clone(), stored.clone());
            }
        }
        Written {
            key: key.clone(),
            etag: Some(etag),
        }
    }

    fn put(&mut self, key: &Key, data: &str, etag: Option<&str>) -> Result<Written, Fault> {
        self.held_as(&key.collection, Role::Edit)?;
        if text::property(data, "UID").as_deref() != Some(key.uid.as_str()) {
            return fault(FaultKind::Invalid, "the UID differs from the key");
        }
        if data.len() > MAX_OBJECT_BYTES {
            return fault(FaultKind::Invalid, "data: the object is too large");
        }
        self.current(key, etag)?;
        Ok(self.store(key, data))
    }

    fn remove(&mut self, key: &Key, etag: &str) -> Result<String, Fault> {
        self.current(key, Some(etag))?;
        let revision = self.calendars.next();
        let books = self.calendars.books.iter_mut();
        let book = books.filter(|book| book.info.id == key.collection);
        let mut data = String::new();
        for book in book {
            book.removed.insert(key.uid.clone(), revision);
            if let Some(stored) = book.objects.remove(&key.uid) {
                data = stored.data;
            }
        }
        Ok(data)
    }

    fn move_to(&mut self, key: &Key, etag: &str, target: &str) -> Result<Written, Fault> {
        let source = self.held_as(&key.collection, Role::Edit)?;
        let into = self.held_as(target, Role::Edit)?;
        let is_alike = source.info.kind == into.info.kind
            && source.owner == into.owner
            && source.info.id != into.info.id;
        if !is_alike {
            let message = "move between two collections of one kind and owner";
            return fault(FaultKind::Invalid, message);
        }
        let data = self.remove(key, etag)?;
        Ok(self.store(&Key::new(target, &key.uid), &data))
    }
}
