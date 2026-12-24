use super::fault;
use crate::collections::{Role, Share};
use crate::host::{Fault, FaultKind};
use crate::sharing::Grantee;
use crate::testing::stand_ins::StandIns;

impl StandIns {
    fn share_of(&self, id: u64, grantee: &Grantee, role: Role) -> Share {
        let wanted = match grantee {
            Grantee::User(id) | Grantee::Group(id) => Some(id),
            Grantee::Everyone => None,
        };
        let party = self.people.iter().find(|party| Some(&party.id) == wanted);
        Share {
            id: id.to_string(),
            grantee: grantee.clone(),
            name: party.map_or_else(
                || wanted.cloned().unwrap_or_default(),
                |party| party.name.clone(),
            ),
            role,
        }
    }

    pub(super) fn shares_of(&self, id: &str) -> Result<Vec<Share>, Fault> {
        let book = self.held_as(id, Role::Manage)?;
        let shares = book.shares.iter();
        Ok(shares
            .map(|(id, grantee, role)| self.share_of(*id, grantee, *role))
            .collect())
    }

    pub(super) fn grant_book(
        &mut self,
        id: &str,
        grantee: &Grantee,
        role: Role,
    ) -> Result<Share, Fault> {
        self.held_as(id, Role::Manage)?;
        if grantee == &Grantee::Everyone {
            let message = "share an address book with people or groups";
            return Err(Fault::new(FaultKind::Invalid, message));
        }
        if role == Role::Owner {
            return fault(FaultKind::Invalid, "a collection has one owner");
        }
        let share = self.books.next();
        for book in &mut self.books.all {
            if book.info.id == id {
                book.shares.retain(|(_, other, _)| other != grantee);
                book.shares.push((share, grantee.clone(), role));
            }
        }
        Ok(self.share_of(share, grantee, role))
    }

    pub(super) fn revoke_book(&mut self, id: &str, share: &str) -> Result<(), Fault> {
        self.held_as(id, Role::Manage)?;
        for book in &mut self.books.all {
            if book.info.id == id {
                book.shares.retain(|(one, ..)| one.to_string() != share);
            }
        }
        Ok(())
    }

    pub(super) fn leave_book(&mut self, id: &str) -> Result<(), Fault> {
        if self.held(id)?.1 == Role::Owner {
            return fault(
                FaultKind::Invalid,
                "your own collection is deleted, not left",
            );
        }
        let person = self.acting.clone();
        for book in &mut self.books.all {
            if book.info.id == id {
                book.left.insert(person.clone());
            }
        }
        Ok(())
    }
}
