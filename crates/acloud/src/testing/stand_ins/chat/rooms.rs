use super::{ADMIN, Answer, FaultKind, MODERATOR, Space, TestChat, at_most, fault, missing};
use crate::Timestamp;
use crate::calls::{Call, Participant, Ticket};
use crate::chat::{Mark, MembershipChange, NewRoom, Notify, Role, Settings};

const MAX_PEOPLE: usize = 50;
const MAX_NAME: usize = 255;
const MAX_CALL_ROOMS: usize = 200;
const TICKET_SECONDS: i64 = 60;

impl TestChat {
    pub(super) fn create(&mut self, person: &str, wanted: &NewRoom) -> Answer<String> {
        at_most(wanted.people.len(), MAX_PEOPLE)?;
        if wanted.direct && wanted.people.len() != 1 {
            return fault(FaultKind::Invalid, "a direct chat has one other person");
        }
        if wanted.name.len() > MAX_NAME || wanted.key.is_empty() || wanted.key.len() > 64 {
            return fault(FaultKind::Invalid, "the key or name is too long");
        }
        let held = (person.to_owned(), format!("room {}", wanted.key));
        if let Some(made) = self.keys.get(&held) {
            return Ok(made.clone());
        }
        let others = wanted.people.iter().map(String::as_str);
        let people: Vec<&str> = [person].into_iter().chain(others).collect();
        let id = self.add_room(&wanted.name, &people);
        if let Some(space) = self.rooms.get_mut(&id) {
            space.direct = wanted.direct;
            for who in &wanted.people {
                space.members.insert(who.clone(), ("invite".to_owned(), 0));
            }
        }
        self.keys.insert(held, id.clone());
        Ok(id)
    }

    pub(super) fn mark_read(&mut self, person: &str, marks: &[Mark]) -> Answer<()> {
        for mark in marks {
            let space = self.inside(person, &mark.room)?;
            if !space.events.iter().any(|one| one.id == mark.event) {
                return missing();
            }
            let read = (mark.event.clone(), Timestamp::now());
            space.read_up_to.insert(person.to_owned(), read);
            self.touched(&mark.room);
        }
        Ok(())
    }

    pub(super) fn set_typing(&mut self, person: &str, room: &str, typing: bool) -> Answer<()> {
        let space = self.inside(person, room)?;
        if typing {
            space.typing.insert(person.to_owned());
        } else {
            space.typing.remove(person);
        }
        self.touched(room);
        Ok(())
    }

    pub(super) fn typists(&mut self, person: &str, room: &str) -> Answer<Vec<String>> {
        Ok(self.inside(person, room)?.typing.iter().cloned().collect())
    }

    pub(super) fn join(&mut self, person: &str, room: &str) -> Answer<()> {
        let Some(space) = self.rooms.get_mut(room) else {
            return missing();
        };
        if !space.is(person, "invite") && !space.is(person, "join") {
            return missing();
        }
        let power = space.power(person);
        space
            .members
            .insert(person.to_owned(), ("join".to_owned(), power));
        self.touched(room);
        Ok(())
    }

    pub(super) fn leave(&mut self, person: &str, room: &str) -> Answer<()> {
        let space = self.rooms.get_mut(room);
        match space.and_then(|space| space.members.get_mut(person)) {
            Some(member) => member.0 = "leave".to_owned(),
            None => return missing(),
        }
        self.touched(room);
        Ok(())
    }

    fn managed(&mut self, person: &str, room: &str, needed: i64) -> Answer<&mut Space> {
        let space = self.inside(person, room)?;
        if space.power(person) < needed {
            return fault(FaultKind::Denied, "");
        }
        Ok(space)
    }

    pub(super) fn change_membership(
        &mut self,
        person: &str,
        room: &str,
        (other, change): (&str, MembershipChange),
    ) -> Answer<()> {
        let needed = match change {
            MembershipChange::Invite => 0,
            _ => MODERATOR,
        };
        let space = self.managed(person, room, needed)?;
        if needed > 0 && space.power(other) >= space.power(person) {
            return fault(FaultKind::Denied, "");
        }
        let state = match change {
            MembershipChange::Invite if space.is(other, "ban") => {
                return fault(FaultKind::Denied, "");
            }
            MembershipChange::Invite => "invite",
            MembershipChange::Ban => "ban",
            MembershipChange::Remove | MembershipChange::Unban => "leave",
        };
        space
            .members
            .insert(other.to_owned(), (state.to_owned(), 0));
        self.touched(room);
        Ok(())
    }

    pub(super) fn set_role(
        &mut self,
        person: &str,
        room: &str,
        other: &str,
        role: Role,
    ) -> Answer<()> {
        let space = self.managed(person, room, ADMIN)?;
        let Some(member) = space.members.get_mut(other) else {
            return missing();
        };
        member.1 = match role {
            Role::Member => 0,
            Role::Moderator => MODERATOR,
            Role::Admin => ADMIN,
        };
        self.touched(room);
        Ok(())
    }

    pub(super) fn set_room(&mut self, person: &str, room: &str, changes: &Settings) -> Answer<()> {
        let space = self.managed(person, room, MODERATOR)?;
        if let Some(name) = &changes.name {
            space.name.clone_from(name);
        }
        if let Some(topic) = &changes.topic {
            space.topic.clone_from(topic);
        }
        if let Some(avatar) = &changes.avatar {
            space.avatar = Some(format!("mxc://example.org/{avatar}"));
        }
        self.touched(room);
        Ok(())
    }

    pub(super) fn set_notify(&mut self, person: &str, room: &str, notify: Notify) -> Answer<()> {
        let space = self.inside(person, room)?;
        space.notify.insert(person.to_owned(), notify);
        Ok(())
    }

    pub(super) fn active(&self, person: &str, rooms: &[String]) -> Answer<Vec<Call>> {
        at_most(rooms.len(), MAX_CALL_ROOMS)?;
        let calls = rooms.iter().filter_map(|id| {
            let space = self.rooms.get(id)?;
            if !space.is(person, "join") || space.calling.is_empty() {
                return None;
            }
            let participants = space.calling.iter().map(|who| Participant {
                person: who.clone(),
                device: "test".to_owned(),
            });
            Some(Call {
                room: id.clone(),
                participants: participants.collect(),
            })
        });
        Ok(calls.collect())
    }

    pub(super) fn join_call(&mut self, person: &str, room: &str) -> Answer<Ticket> {
        if self.no_calls {
            return fault(FaultKind::Unavailable, "calls are not set up");
        }
        self.inside(person, room)?;
        self.start_call(room, person);
        let now = Timestamp::now().unix_micros() / 1_000_000;
        Ok(Ticket {
            id: format!("ticket-{}", self.number()),
            expires_at: Timestamp::from_unix_seconds(now + TICKET_SECONDS),
        })
    }

    pub(super) fn leave_call(&mut self, person: &str, room: &str) -> Answer<()> {
        self.inside(person, room)?.calling.remove(person);
        self.touched(room);
        Ok(())
    }
}
