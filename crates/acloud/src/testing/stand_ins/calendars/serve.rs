use super::fault;
use super::people::address;
use crate::Timestamp;
use crate::collections::scheduling::{FreeBusy, Invitation, Rsvp};
use crate::collections::{
    Applied, Category, Collection, Delta, Details, Entries, Fetched, Filter, Key, Kind, ObjectPage,
    Operation, Role, Share, Span,
};
use crate::host::{Answer, Calendars, FaultKind};
use crate::sharing::Grantee;
use crate::testing::stand_ins::Local;

impl Calendars for Local {
    fn all(&mut self, kind: Kind) -> Answer<Vec<Collection>> {
        let mut held = self.0.borrow_mut();
        let books = held.calendars.books.iter();
        let has_own = books
            .filter(|book| book.owner == held.acting && book.info.kind == kind)
            .any(|book| book.info.is_default);
        if !has_own {
            let name = match kind {
                Kind::Calendar => "Personal",
                Kind::AddressBook => "Contacts",
            };
            let details = Details {
                name: name.to_owned(),
                ..Details::default()
            };
            held.add_book(kind, &details, true);
        }
        let books = held.calendars.books.iter();
        let seen = books.filter(|book| book.info.kind == kind);
        Ok(seen
            .filter_map(|book| Some(held.shown(book, held.role(&held.acting, book)?)))
            .collect())
    }

    fn create(&mut self, kind: Kind, details: &Details) -> Answer<Collection> {
        let mut held = self.0.borrow_mut();
        let id = held.create_book(kind, details)?;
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
        held.calendars.books.retain(|book| book.info.id != id);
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

    fn between(
        &mut self,
        collections: &[&str],
        start: Timestamp,
        end: Timestamp,
        after: Option<&str>,
    ) -> Answer<Span> {
        let span = (start.unix_seconds(), end.unix_seconds());
        self.0.borrow().between(collections, span, after)
    }

    fn changes(&mut self, id: &str, token: Option<&str>, limit: u32) -> Answer<Delta> {
        self.0.borrow().delta(id, token, limit)
    }

    fn apply(&mut self, operations: &[Operation], quietly: bool) -> Answer<Applied> {
        self.0.borrow_mut().apply(operations, quietly)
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

    fn respond(&mut self, key: &Key, _answer: Rsvp) -> Answer<Applied> {
        self.0.borrow_mut().answered(key)
    }

    fn invitations(&mut self, limit: u32) -> Answer<Vec<Invitation>> {
        Ok(self.0.borrow().invited(limit))
    }

    fn addresses(&mut self, people: &[&str]) -> Answer<Vec<String>> {
        self.0.borrow().addresses_of(people)
    }

    fn my_addresses(&mut self) -> Answer<Vec<String>> {
        let own = self.0.borrow();
        Ok(vec![address(&own.acting)])
    }

    fn free_busy(
        &mut self,
        people: &[&str],
        start: Timestamp,
        end: Timestamp,
    ) -> Answer<Vec<FreeBusy>> {
        Ok(self.0.borrow().free_times(people, start, end))
    }
}
