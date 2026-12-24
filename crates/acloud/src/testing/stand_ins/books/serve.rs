use super::fault;
use crate::collections::{
    Category, Collection, Delta, Details, Entries, Fetched, Filter, Key, ObjectPage, Operation,
    Role, Share, Written,
};
use crate::host::{Answer, Collections, FaultKind};
use crate::sharing::Grantee;
use crate::testing::stand_ins::Local;

impl Collections for Local {
    fn all(&mut self) -> Answer<Vec<Collection>> {
        let mut held = self.0.borrow_mut();
        let mut own = held.books.all.iter();
        if !own.any(|book| book.owner == held.acting && book.info.is_default) {
            let details = Details {
                name: "Contacts".to_owned(),
                ..Details::default()
            };
            held.add_book(&details, true);
        }
        let books = held.books.all.iter();
        Ok(books
            .filter_map(|book| Some(held.shown(book, held.role(&held.acting, book)?)))
            .collect())
    }

    fn create(&mut self, details: &Details) -> Answer<Collection> {
        let mut held = self.0.borrow_mut();
        let id = held.create_book(details)?;
        let (book, role) = held.held(&id)?;
        Ok(held.shown(book, role))
    }

    fn update(&mut self, id: &str, details: &Details) -> Answer<Collection> {
        let mut held = self.0.borrow_mut();
        held.update_book(id, details)?;
        let (book, role) = held.held(id)?;
        Ok(held.shown(book, role))
    }

    fn delete(&mut self, id: &str) -> Answer<()> {
        let mut held = self.0.borrow_mut();
        if held.held_as(id, Role::Owner)?.info.is_default {
            return fault(FaultKind::Invalid, "the default collection stays");
        }
        held.books.all.retain(|book| book.info.id != id);
        Ok(())
    }

    fn entries(
        &mut self,
        collections: &[&str],
        filter: &Filter,
        after: Option<&str>,
        limit: u32,
    ) -> Answer<Entries> {
        self.0.borrow().entries(collections, filter, after, limit)
    }

    fn categories(&mut self, collections: &[&str]) -> Answer<Vec<Category>> {
        self.0.borrow().categories(collections)
    }

    fn objects(&mut self, id: &str, after: Option<&str>, limit: u32) -> Answer<ObjectPage> {
        self.0.borrow().objects(id, after, limit)
    }

    fn get(&mut self, keys: &[Key]) -> Answer<Fetched> {
        self.0.borrow().fetched(keys)
    }

    fn changes(&mut self, id: &str, token: Option<&str>, limit: u32) -> Answer<Delta> {
        self.0.borrow().delta(id, token, limit)
    }

    fn apply(&mut self, operations: &[Operation]) -> Answer<Vec<Written>> {
        self.0.borrow_mut().apply(operations)
    }

    fn shares(&mut self, id: &str) -> Answer<Vec<Share>> {
        self.0.borrow().shares_of(id)
    }

    fn grant(&mut self, id: &str, grantee: &Grantee, role: Role) -> Answer<Share> {
        self.0.borrow_mut().grant_book(id, grantee, role)
    }

    fn revoke(&mut self, id: &str, share: &str) -> Answer<()> {
        self.0.borrow_mut().revoke_book(id, share)
    }

    fn leave(&mut self, id: &str) -> Answer<()> {
        self.0.borrow_mut().leave_book(id)
    }
}
