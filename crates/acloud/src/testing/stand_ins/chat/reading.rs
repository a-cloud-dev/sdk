use std::collections::BTreeSet;

use super::{Answer, FaultKind, MODERATOR, Space, TestChat, at_most, fault, missing};
use crate::chat::{Changes, Details, Entry, Member, Position, Receipt, Room, RoomPage, Timeline};

const MAX_ROOMS: u32 = 100;
const MAX_EVENTS: u32 = 100;
const MESSAGE: &str = "m.room.message";

fn summary(person: &str, id: &str, space: &Space) -> Room {
    let read = space.read_up_to.get(person);
    let read = read.and_then(|(event, _)| space.events.iter().find(|one| one.id == *event));
    let read = read.map_or(0, |one| one.cursor);
    let unread = space.events.iter().filter(|one| {
        one.cursor > read && one.kind == MESSAGE && one.person.as_deref() != Some(person)
    });
    let mentioned = |one: &&Entry| {
        let mentions = one
            .content
            .as_ref()
            .and_then(|content| content.get("mentions"));
        let all = mentions.and_then(serde_json::Value::as_array);
        all.is_some_and(|all| all.iter().any(|one| one.as_str() == Some(person)))
    };
    Room {
        id: id.to_owned(),
        name: space.name.clone(),
        topic: space.topic.clone(),
        kind: if space.direct { "direct" } else { "room" }.to_owned(),
        avatar: space.avatar.clone(),
        encrypted: space.encrypted,
        invited: space.is(person, "invite"),
        unread: u32::try_from(unread.clone().count()).unwrap_or(u32::MAX),
        mentions: u32::try_from(unread.filter(mentioned).count()).unwrap_or(u32::MAX),
        latest: space.events.last().cloned(),
    }
}

fn latest(room: &Room) -> u64 {
    room.latest.as_ref().map_or(0, |one| one.cursor)
}

impl TestChat {
    fn visible(&self, person: &str) -> Vec<Room> {
        let mine = self
            .rooms
            .iter()
            .filter(|(_, space)| space.is(person, "join") || space.is(person, "invite"));
        let mut all: Vec<Room> = mine.map(|(id, space)| summary(person, id, space)).collect();
        all.sort_by(|a, b| latest(b).cmp(&latest(a)).then(b.id.cmp(&a.id)));
        all
    }

    pub(super) fn room_page(
        &self,
        person: &str,
        after: Option<&str>,
        limit: u32,
    ) -> Answer<RoomPage> {
        let mut all = self.visible(person);
        if let Some(after) = after {
            let Some(at) = all.iter().position(|room| room.id == after) else {
                return fault(FaultKind::Invalid, "not a room cursor");
            };
            all.drain(..=at);
        }
        let limit = limit.clamp(1, MAX_ROOMS) as usize;
        let next = (all.len() > limit).then(|| all[limit - 1].id.clone());
        all.truncate(limit);
        Ok(RoomPage { items: all, next })
    }

    pub(super) fn summaries_of(&self, person: &str, rooms: &[String]) -> Answer<Vec<Room>> {
        at_most(rooms.len(), MAX_ROOMS as usize)?;
        let all = self.visible(person).into_iter();
        Ok(all.filter(|room| rooms.contains(&room.id)).collect())
    }

    pub(super) fn details(&mut self, person: &str, room: &str) -> Answer<Details> {
        let space = self.inside(person, room)?;
        let power = space.power(person);
        let members = space.members.iter().map(|(who, (state, power))| Member {
            person: Some(who.clone()),
            address: format!("@{who}:example.org"),
            name: who.clone(),
            membership: state.clone(),
            power: *power,
        });
        let receipts = space.read_up_to.iter().map(|(who, (event, at))| Receipt {
            person: who.clone(),
            event: event.clone(),
            at: *at,
        });
        Ok(Details {
            room: summary(person, room, space),
            members: members.collect(),
            can_send: !space.encrypted,
            can_invite: power >= MODERATOR || !space.direct,
            can_manage: power >= MODERATOR,
            notify: space.notify.get(person).copied().unwrap_or_default(),
            receipts: receipts.collect(),
            typing: space.typing.iter().cloned().collect(),
        })
    }

    pub(super) fn timeline(
        &mut self,
        person: &str,
        (room, thread): (&str, Option<&str>),
        position: &Position,
        limit: u32,
    ) -> Answer<Timeline> {
        let events = &self.inside(person, room)?.events;
        let wanted: Vec<&Entry> = events
            .iter()
            .filter(|one| thread.is_none_or(|root| one.thread.as_deref() == Some(root)))
            .collect();
        let limit = limit.clamp(1, MAX_EVENTS) as usize;
        let at = |cursor: &str| -> Answer<usize> {
            let Ok(cursor) = cursor.parse::<u64>() else {
                return fault(FaultKind::Invalid, "not a timeline cursor");
            };
            Ok(wanted.partition_point(|one| one.cursor < cursor))
        };
        let (start, end) = match position {
            Position::Newest => (wanted.len().saturating_sub(limit), wanted.len()),
            Position::Before(cursor) => {
                let end = at(cursor)?;
                (end.saturating_sub(limit), end)
            }
            Position::After(cursor) => {
                let mut start = at(cursor)?;
                if wanted
                    .get(start)
                    .is_some_and(|one| one.cursor.to_string() == *cursor)
                {
                    start += 1;
                }
                (start, (start + limit).min(wanted.len()))
            }
            Position::Around(event) => {
                let Some(middle) = wanted.iter().position(|one| one.id == *event) else {
                    return missing();
                };
                let start = middle.saturating_sub(limit / 2);
                (start, (start + limit).min(wanted.len()))
            }
        };
        let shown = &wanted[start..end];
        let first = shown.first().map(|one| one.cursor.to_string());
        let last = shown.last().map(|one| one.cursor.to_string());
        Ok(Timeline {
            events: shown.iter().map(|one| (*one).clone()).collect(),
            previous: first.filter(|_| start > 0),
            next: last.filter(|_| end < wanted.len()),
        })
    }

    pub(super) fn events_of(&self, person: &str, ids: &[String]) -> Answer<Vec<Entry>> {
        at_most(ids.len(), MAX_EVENTS as usize)?;
        let mine = self.rooms.values().filter(|space| space.is(person, "join"));
        let all = mine.flat_map(|space| &space.events);
        Ok(all.filter(|one| ids.contains(&one.id)).cloned().collect())
    }

    pub(super) fn found(
        &self,
        person: &str,
        room: Option<&str>,
        (text, after): (&str, Option<&str>),
        limit: u32,
    ) -> Answer<Timeline> {
        if !(2..=200).contains(&text.chars().count()) {
            return fault(FaultKind::Invalid, "a search has 2 to 200 characters");
        }
        let text = text.to_lowercase();
        let after = after.and_then(|cursor| cursor.parse::<u64>().ok());
        let mine = self
            .rooms
            .iter()
            .filter(|(id, space)| space.is(person, "join") && room.is_none_or(|one| one == *id));
        let mut hits: Vec<Entry> = mine
            .flat_map(|(_, space)| &space.events)
            .filter(|one| one.text().to_lowercase().contains(&text))
            .filter(|one| after.is_none_or(|cursor| one.cursor < cursor))
            .cloned()
            .collect();
        hits.sort_by_key(|one| std::cmp::Reverse(one.cursor));
        let limit = limit.clamp(1, MAX_EVENTS) as usize;
        let next = (hits.len() > limit).then(|| hits[limit - 1].cursor.to_string());
        hits.truncate(limit);
        Ok(Timeline {
            events: hits,
            previous: None,
            next,
        })
    }

    pub(super) fn changes(&self, person: &str, token: Option<&str>) -> Answer<Changes> {
        let now = self.last.to_string();
        let Some(token) = token else {
            return Ok(Changes {
                token: now,
                ..Changes::default()
            });
        };
        let Ok(since) = token.parse::<u64>() else {
            return Ok(Changes {
                token: now,
                reset: true,
                rooms: Vec::new(),
            });
        };
        let changed = self.log.iter().filter(|(at, _)| *at > since);
        let mine = changed.filter(|(_, room)| {
            let space = self.rooms.get(room);
            space.is_some_and(|space| space.members.contains_key(person))
        });
        let rooms: BTreeSet<String> = mine.map(|(_, room)| room.clone()).collect();
        Ok(Changes {
            rooms: rooms.into_iter().collect(),
            token: now,
            reset: false,
        })
    }
}
