use std::collections::BTreeSet;

use super::{Book, Stored, card, fault};
use crate::collections::{Collection, Details, Key, Operation, Role, Written};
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
    pub(super) fn add_book(&mut self, details: &Details, is_default: bool) -> String {
        let id = format!("c{}", self.books.next());
        let info = Collection {
            id: id.clone(),
            name: details.name.clone(),
            description: details.description.clone(),
            color: details.color.clone(),
            role: Role::Owner,
            owner: String::new(),
            owner_name: String::new(),
            is_default,
            token: String::new(),
        };
        self.books.all.push(Book {
            info,
            owner: self.acting.clone(),
            shares: Vec::new(),
            left: BTreeSet::new(),
            objects: Default::default(),
            removed: Default::default(),
        });
        id
    }

    pub(super) fn create_book(&mut self, details: &Details) -> Result<String, Fault> {
        require_name(details)?;
        let books = self.books.all.iter();
        let own = books.filter(|book| book.owner == self.acting);
        if own.count() >= MAX_COLLECTIONS {
            return fault(FaultKind::Limit, "the collection is full");
        }
        Ok(self.add_book(details, false))
    }

    pub(super) fn update_book(&mut self, id: &str, details: &Details) -> Result<(), Fault> {
        require_name(details)?;
        self.held_as(id, Role::Manage)?;
        for book in &mut self.books.all {
            if book.info.id == id {
                book.info.name = details.name.clone();
                book.info.description = details.description.clone();
                book.info.color = details.color.clone();
            }
        }
        Ok(())
    }

    /// All of the operations or none.
    pub(super) fn apply(&mut self, operations: &[Operation]) -> Result<Vec<Written>, Fault> {
        if operations.len() > MAX_OPERATIONS {
            return fault(FaultKind::Limit, "at most 200 operations");
        }
        let before = self.books.all.clone();
        let mut applied = Vec::with_capacity(operations.len());
        for operation in operations {
            match self.operate(operation) {
                Ok(written) => applied.push(written),
                Err(refused) => {
                    self.books.all = before;
                    return Err(refused);
                }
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
        let revision = self.books.next();
        let etag = format!("e{revision}");
        let stored = Stored {
            etag: etag.clone(),
            data: data.to_owned(),
            revision,
        };
        for book in &mut self.books.all {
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
        if card::property(data, "UID").as_deref() != Some(key.uid.as_str()) {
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
        let revision = self.books.next();
        let books = self.books.all.iter_mut();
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
        if source.owner != into.owner || source.info.id == into.info.id {
            let message = "move between two collections of one owner";
            return fault(FaultKind::Invalid, message);
        }
        let data = self.remove(key, etag)?;
        Ok(self.store(&Key::new(target, &key.uid), &data))
    }
}
