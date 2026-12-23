//! Sharing, invitations and free times.

use super::{fault, text};
use crate::Timestamp;
use crate::collections::scheduling::{Busy, FreeBusy, Invitation};
use crate::collections::{Applied, Key, Role, Share, Written};
use crate::directory::PartyKind;
use crate::host::{Fault, FaultKind};
use crate::sharing::Grantee;
use crate::testing::stand_ins::StandIns;

const MOST_PEOPLE: usize = 200;

/// Here the id of a person is also their user name.
pub(super) fn address(person: &str) -> String {
    format!("principal:principals/users/{person}")
}

impl StandIns {
    pub(super) fn addresses_of(&self, people: &[&str]) -> Result<Vec<String>, Fault> {
        if people.len() > MOST_PEOPLE {
            return fault(FaultKind::Limit, "at most 200 people at once");
        }
        let is_known = |id: &&&str| {
            let mut all = self.people.iter();
            **id == self.acting
                || all.any(|party| party.kind == PartyKind::User && party.id == **id)
        };
        if people.iter().filter(is_known).count() < people.len() {
            return fault(FaultKind::NotFound, "");
        }
        Ok(people.iter().map(|id| address(id)).collect())
    }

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
            let message = "share a calendar with people or groups";
            return Err(Fault::new(FaultKind::Invalid, message));
        }
        if role == Role::Owner {
            return fault(FaultKind::Invalid, "a collection has one owner");
        }
        let share = self.calendars.next();
        for book in &mut self.calendars.books {
            if book.info.id == id {
                book.shares.retain(|(_, other, _)| other != grantee);
                book.shares.push((share, grantee.clone(), role));
            }
        }
        Ok(self.share_of(share, grantee, role))
    }

    pub(super) fn revoke_book(&mut self, id: &str, share: &str) -> Result<(), Fault> {
        self.held_as(id, Role::Manage)?;
        for book in &mut self.calendars.books {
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
        for book in &mut self.calendars.books {
            if book.info.id == id {
                book.left.insert(person.clone());
            }
        }
        Ok(())
    }

    fn data_of(&self, key: &Key) -> Option<&str> {
        let book = self.calendars.book(&key.collection)?;
        Some(book.objects.get(&key.uid)?.data.as_str())
    }

    pub(super) fn invited(&self, limit: u32) -> Vec<Invitation> {
        let waiting = self.calendars.invitations.iter();
        let mine = waiting.filter(|(person, ..)| person == &self.acting);
        mine.filter_map(|(_, key, organizer)| {
            let data = self.data_of(key)?;
            Some(Invitation {
                key: key.clone(),
                title: text::title(data),
                start: Timestamp::from_unix_seconds(text::span(data)?.0),
                organizer: organizer.clone(),
            })
        })
        .take(limit.min(100) as usize)
        .collect()
    }

    pub(super) fn answered(&mut self, key: &Key) -> Result<Applied, Fault> {
        self.held(&key.collection)?;
        let before = self.calendars.invitations.len();
        let person = &self.acting;
        self.calendars
            .invitations
            .retain(|(invited, other, _)| invited != person || other != key);
        if self.calendars.invitations.len() == before {
            return fault(FaultKind::Invalid, "you are not invited");
        }
        let book = self.calendars.book(&key.collection);
        let etag = book.and_then(|book| Some(book.objects.get(&key.uid)?.etag.clone()));
        Ok(Applied {
            items: vec![Written {
                key: key.clone(),
                etag,
            }],
            not_notified: Vec::new(),
        })
    }

    pub(super) fn free_times(
        &self,
        people: &[&str],
        start: Timestamp,
        end: Timestamp,
    ) -> Vec<FreeBusy> {
        let person = |id: &&str| {
            let party = self.people.iter().find(|party| party.id == *id);
            let taken = self.calendars.busy.get(*id);
            let inside = |span: &&Busy| span.start < end && span.end > start;
            FreeBusy {
                person: (*id).to_owned(),
                name: party.map_or_else(String::new, |party| party.name.clone()),
                visible: true,
                spans: taken
                    .map(|spans| spans.iter().filter(inside).cloned().collect())
                    .unwrap_or_default(),
            }
        };
        people.iter().map(person).collect()
    }
}
