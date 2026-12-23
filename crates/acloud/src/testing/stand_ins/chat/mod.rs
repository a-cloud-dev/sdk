//! Chat in memory. It follows the limits of the server; nothing leaves the test.

mod reading;
mod rooms;
mod serve;
mod writing;

use std::collections::{BTreeMap, BTreeSet};

use crate::Timestamp;
use crate::chat::{Entry, Notify};
use crate::host::{Fault, FaultKind};

type Answer<T> = Result<T, Fault>;

fn fault<T>(kind: FaultKind, message: &str) -> Answer<T> {
    Err(Fault::new(kind, message))
}

fn missing<T>() -> Answer<T> {
    fault(FaultKind::NotFound, "")
}

fn at_most(found: usize, most: usize) -> Answer<()> {
    if found > most {
        return fault(FaultKind::Limit, "too many at once");
    }
    Ok(())
}

const ADMIN: i64 = 100;
const MODERATOR: i64 = 50;

#[derive(Default)]
struct Space {
    name: String,
    topic: String,
    avatar: Option<String>,
    direct: bool,
    encrypted: bool,
    /// Membership and power by person.
    members: BTreeMap<String, (String, i64)>,
    events: Vec<Entry>,
    read_up_to: BTreeMap<String, (String, Timestamp)>,
    notify: BTreeMap<String, Notify>,
    typing: BTreeSet<String>,
    calling: BTreeSet<String>,
}

impl Space {
    fn is(&self, person: &str, membership: &str) -> bool {
        let found = self.members.get(person);
        found.is_some_and(|(state, _)| state == membership)
    }

    fn power(&self, person: &str) -> i64 {
        self.members.get(person).map_or(0, |(_, power)| *power)
    }
}

/// What the chat stand-in holds, under `stand_ins().chat`.
#[derive(Default)]
pub struct TestChat {
    rooms: BTreeMap<String, Space>,
    /// Which room changed, in order.
    log: Vec<(u64, String)>,
    keys: BTreeMap<(String, String), String>,
    last: u64,
    /// Calls are not set up on this server.
    pub no_calls: bool,
}

impl TestChat {
    fn number(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    fn touched(&mut self, room: &str) {
        let at = self.number();
        self.log.push((at, room.to_owned()));
    }

    /// The room, if `person` is in it.
    fn inside(&mut self, person: &str, room: &str) -> Answer<&mut Space> {
        let found = self.rooms.get_mut(room);
        match found.filter(|space| space.is(person, "join")) {
            Some(space) => Ok(space),
            None => missing(),
        }
    }

    fn post(&mut self, room: &str, sender: &str, kind: &str, content: serde_json::Value) -> String {
        let cursor = self.number();
        let id = format!("${cursor}");
        let entry = Entry {
            id: id.clone(),
            room: room.to_owned(),
            cursor,
            sender: format!("@{sender}:example.org"),
            person: Some(sender.to_owned()),
            sender_name: sender.to_owned(),
            kind: kind.to_owned(),
            state_key: None,
            content: Some(content),
            edited: false,
            redacted: false,
            encrypted: false,
            at: Timestamp::now(),
            transaction: None,
            thread: None,
            reply_to: None,
            replies: 0,
            reactions: Vec::new(),
        };
        if let Some(space) = self.rooms.get_mut(room) {
            space.events.push(entry);
        }
        self.touched(room);
        id
    }

    /// A room with these people, the first one its admin. Answers its id.
    pub fn add_room(&mut self, name: &str, people: &[&str]) -> String {
        let id = format!("!{}:example.org", self.number());
        let members = people.iter().enumerate().map(|(at, person)| {
            let power = if at == 0 { ADMIN } else { 0 };
            ((*person).to_owned(), ("join".to_owned(), power))
        });
        let space = Space {
            name: name.to_owned(),
            members: members.collect(),
            ..Space::default()
        };
        self.rooms.insert(id.clone(), space);
        self.touched(&id);
        id
    }

    /// A message of someone. Answers its id.
    pub fn say(&mut self, room: &str, person: &str, text: &str) -> String {
        let content = serde_json::json!({ "msgtype": "m.text", "body": text });
        self.post(room, person, "m.room.message", content)
    }

    pub fn encrypt(&mut self, room: &str) {
        if let Some(space) = self.rooms.get_mut(room) {
            space.encrypted = true;
        }
    }

    /// Who is in a call of this room.
    pub fn start_call(&mut self, room: &str, person: &str) {
        if let Some(space) = self.rooms.get_mut(room) {
            space.calling.insert(person.to_owned());
        }
        self.touched(room);
    }
}
