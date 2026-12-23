use serde_json::{Value, json};

use super::{Answer, FaultKind, TestChat, at_most, fault, missing};
use crate::blobs::Blob;
use crate::chat::{Content, Message, Reaction};

const MAX_MESSAGES: usize = 20;
const MAX_TEXT: usize = 32 * 1024;
const MAX_KEY: usize = 64;
const MAX_MENTIONS: usize = 50;
const MAX_REACTION: usize = 64;

fn worded(text: &str) -> Answer<&str> {
    if text.trim().is_empty() || text.len() > MAX_TEXT {
        return fault(FaultKind::Invalid, "a message has 1 byte to 32 KiB of text");
    }
    Ok(text)
}

impl TestChat {
    /// What was done under this key, or does it now.
    fn once(
        &mut self,
        person: &str,
        key: &str,
        work: impl FnOnce(&mut Self) -> Answer<String>,
    ) -> Answer<String> {
        if key.is_empty() || key.len() > MAX_KEY {
            return fault(FaultKind::Invalid, "a key has 1 to 64 bytes");
        }
        let held = (person.to_owned(), key.to_owned());
        if let Some(done) = self.keys.get(&held) {
            return Ok(done.clone());
        }
        let done = work(self)?;
        self.keys.insert(held, done.clone());
        Ok(done)
    }

    fn writable(&mut self, person: &str, room: &str) -> Answer<()> {
        if self.inside(person, room)?.encrypted {
            return fault(FaultKind::Conflict, "the room is end-to-end encrypted");
        }
        Ok(())
    }

    fn own(&mut self, person: &str, room: &str, event: &str) -> Answer<usize> {
        let events = &self.inside(person, room)?.events;
        let Some(at) = events.iter().position(|one| one.id == event) else {
            return missing();
        };
        if events[at].person.as_deref() != Some(person) {
            return fault(FaultKind::Denied, "");
        }
        Ok(at)
    }

    pub(super) fn send(
        &mut self,
        person: &str,
        messages: &[(&Message, Option<Blob>)],
    ) -> Answer<Vec<String>> {
        at_most(messages.len(), MAX_MESSAGES)?;
        let sent = messages
            .iter()
            .map(|(message, file)| self.send_one(person, message, file.as_ref()));
        sent.collect()
    }

    fn send_one(&mut self, person: &str, message: &Message, file: Option<&Blob>) -> Answer<String> {
        self.writable(person, &message.room)?;
        self.once(person, &message.key, |chat| {
            at_most(message.mentions.len(), MAX_MENTIONS)?;
            let mut content = match &message.content {
                Content::Text(text) => json!({ "msgtype": "m.text", "body": worded(text)? }),
                Content::Emote(text) => json!({ "msgtype": "m.emote", "body": worded(text)? }),
                Content::File { caption, .. } => {
                    let Some(file) = file else {
                        return missing();
                    };
                    let body = match caption.trim() {
                        "" => &file.name,
                        _ => worded(caption)?,
                    };
                    let url = format!("mxc://example.org/{}", file.id);
                    json!({ "msgtype": "m.file", "body": body, "filename": file.name, "url": url })
                }
            };
            content["mentions"] = json!(message.mentions);
            let id = chat.post(&message.room, person, "m.room.message", content);
            let events = &mut chat.inside(person, &message.room)?.events;
            if let Some(root) = &message.thread
                && let Some(root) = events.iter_mut().find(|one| one.id == *root)
            {
                root.replies += 1;
            }
            if let Some(entry) = events.iter_mut().find(|one| one.id == id) {
                entry.thread.clone_from(&message.thread);
                entry.reply_to.clone_from(&message.reply_to);
                entry.transaction = Some(message.key.clone());
            }
            Ok(id)
        })
    }

    pub(super) fn edit(
        &mut self,
        person: &str,
        room: &str,
        (event, text): (&str, &str),
        key: &str,
    ) -> Answer<String> {
        self.writable(person, room)?;
        let at = self.own(person, room, event)?;
        self.once(person, key, |chat| {
            let text = worded(text)?.to_owned();
            let entry = &mut chat.inside(person, room)?.events[at];
            entry.content = Some(json!({ "msgtype": "m.text", "body": text }));
            entry.edited = true;
            let edit = entry.id.clone();
            chat.touched(room);
            Ok(edit)
        })
    }

    pub(super) fn react(
        &mut self,
        person: &str,
        room: &str,
        (event, reaction): (&str, &str),
        key: &str,
    ) -> Answer<String> {
        if reaction.is_empty() || reaction.len() > MAX_REACTION {
            return fault(FaultKind::Invalid, "a reaction has 1 to 64 bytes");
        }
        self.inside(person, room)?;
        self.once(person, key, |chat| {
            let id = format!("$r{}", chat.number());
            let events = &mut chat.inside(person, room)?.events;
            let Some(entry) = events.iter_mut().find(|one| one.id == event) else {
                return missing();
            };
            let found = entry.reactions.iter_mut().find(|one| one.key == reaction);
            match found {
                Some(found) if !found.people.iter().any(|one| one == person) => {
                    found.count += 1;
                    found.people.push(person.to_owned());
                    found.mine = Some(id.clone());
                }
                Some(_) => return fault(FaultKind::Conflict, "already reacted with this"),
                None => entry.reactions.push(Reaction {
                    key: reaction.to_owned(),
                    count: 1,
                    people: vec![person.to_owned()],
                    mine: Some(id.clone()),
                }),
            }
            chat.touched(room);
            Ok(id)
        })
    }

    pub(super) fn redact(
        &mut self,
        person: &str,
        room: &str,
        event: &str,
        key: &str,
    ) -> Answer<()> {
        let moderates = self.inside(person, room)?.power(person) >= super::MODERATOR;
        self.once(person, key, |chat| {
            let events = &mut chat.inside(person, room)?.events;
            let mine = |one: &Reaction| one.mine.as_deref() == Some(event);
            if let Some(entry) = events.iter_mut().find(|one| one.reactions.iter().any(mine)) {
                for reaction in entry.reactions.iter_mut().filter(|one| mine(one)) {
                    reaction.count = reaction.count.saturating_sub(1);
                    reaction.people.retain(|one| one != person);
                    reaction.mine = None;
                }
                entry.reactions.retain(|one| one.count > 0);
            } else {
                let Some(entry) = events.iter_mut().find(|one| one.id == event) else {
                    return missing();
                };
                if entry.person.as_deref() != Some(person) && !moderates {
                    return fault(FaultKind::Denied, "");
                }
                entry.redacted = true;
                entry.content = Some(Value::Object(serde_json::Map::new()));
            }
            chat.touched(room);
            Ok(String::new())
        })
        .map(drop)
    }
}
