//! Calendars, address books and scheduling: written down, with fixed answers.

use crate::host::Journal;
use crate::host::bindings::acloud::platform::{collections, scheduling, types};

type Answer<T> = Result<T, types::Error>;

fn key(uid: &str) -> collections::ObjectKey {
    collections::ObjectKey {
        collection: "c1".to_owned(),
        uid: uid.to_owned(),
    }
}

fn collection(name: &str) -> collections::Collection {
    collections::Collection {
        id: "c1".to_owned(),
        kind: collections::Kind::Calendar,
        name: name.to_owned(),
        description: String::new(),
        color: "#000000".to_owned(),
        timezone: "Europe/Berlin".to_owned(),
        components: vec!["VEVENT".to_owned()],
        role: collections::Role::Owner,
        owner: "7".to_owned(),
        owner_name: "Ada".to_owned(),
        is_default: true,
        token: "t1".to_owned(),
    }
}

fn object(uid: &str) -> collections::Object {
    collections::Object {
        key: key(uid),
        etag: "e1".to_owned(),
        component: "VEVENT".to_owned(),
        data: "data".to_owned(),
        masked: false,
    }
}

fn share() -> collections::Share {
    collections::Share {
        id: "s1".to_owned(),
        grantee: collections::Grantee::User("3".to_owned()),
        name: "Grace".to_owned(),
        role: collections::Role::Edit,
    }
}

impl collections::Host for Journal {
    fn all(&mut self, _: collections::Kind) -> Answer<Vec<collections::Collection>> {
        Ok(vec![collection("Personal")])
    }

    fn create(
        &mut self,
        _: collections::Kind,
        details: collections::Details,
    ) -> Answer<collections::Collection> {
        self.note(format!("new calendar {}", details.name));
        Ok(collection(&details.name))
    }

    fn update(
        &mut self,
        id: String,
        details: collections::Details,
    ) -> Answer<collections::Collection> {
        self.note(format!("rename {id} {}", details.name));
        Ok(collection(&details.name))
    }

    fn delete(&mut self, id: String) -> Answer<()> {
        self.note(format!("delete {id}"));
        Ok(())
    }

    fn entries(
        &mut self,
        _: Vec<String>,
        _: collections::Filter,
        _: Option<String>,
        _: u32,
    ) -> Answer<collections::EntryPage> {
        let entry = collections::Entry {
            key: key("a"),
            etag: "e1".to_owned(),
            title: "Planning".to_owned(),
        };
        Ok(collections::EntryPage {
            items: vec![entry],
            total: 1,
            next: None,
        })
    }

    fn categories(&mut self, _: Vec<String>) -> Answer<Vec<collections::Category>> {
        Ok(vec![collections::Category {
            name: "Work".to_owned(),
            count: 1,
        }])
    }

    fn objects(&mut self, _: String, _: Option<String>, _: u32) -> Answer<collections::ObjectPage> {
        Ok(collections::ObjectPage {
            items: vec![object("a")],
            next: None,
        })
    }

    fn get(&mut self, keys: Vec<collections::ObjectKey>) -> Answer<collections::Fetched> {
        Ok(collections::Fetched {
            items: keys.iter().map(|key| object(&key.uid)).collect(),
            rest: Vec::new(),
        })
    }

    fn between(
        &mut self,
        _: Vec<String>,
        start: i64,
        end: i64,
        _: Option<String>,
    ) -> Answer<collections::Span> {
        self.note(format!("between {start} {end}"));
        Ok(collections::Span {
            objects: vec![object("a")],
            occurrences: vec![collections::Occurrence {
                key: key("a"),
                start,
                end,
            }],
            truncated: Vec::new(),
            next: None,
        })
    }

    fn changes(&mut self, _: String, _: Option<String>, _: u32) -> Answer<collections::Delta> {
        Ok(collections::Delta {
            changed: vec![object("a")],
            removed: vec!["b".to_owned()],
            token: "t2".to_owned(),
            more: false,
        })
    }

    fn apply_quietly(
        &mut self,
        operations: Vec<collections::Operation>,
    ) -> Answer<collections::Applied> {
        self.note("quietly".to_owned());
        self.apply(operations)
    }

    fn apply(&mut self, operations: Vec<collections::Operation>) -> Answer<collections::Applied> {
        for operation in &operations {
            self.note(match operation {
                collections::Operation::Put(put) => format!("put {}", put.key.uid),
                collections::Operation::Remove(gone) => format!("remove {}", gone.key.uid),
                collections::Operation::Move(moved) => {
                    format!("move {} to {}", moved.key.uid, moved.target)
                }
            });
        }
        Ok(collections::Applied {
            items: Vec::new(),
            not_notified: vec!["x".to_owned()],
        })
    }

    fn shares(&mut self, _: String) -> Answer<Vec<collections::Share>> {
        Ok(vec![share()])
    }

    fn grant(
        &mut self,
        id: String,
        _: collections::Grantee,
        _: collections::Role,
    ) -> Answer<collections::Share> {
        self.note(format!("share {id}"));
        Ok(share())
    }

    fn revoke(&mut self, id: String, share: String) -> Answer<()> {
        self.note(format!("unshare {id} {share}"));
        Ok(())
    }

    fn leave(&mut self, id: String) -> Answer<()> {
        self.note(format!("leave {id}"));
        Ok(())
    }
}

impl scheduling::Host for Journal {
    fn respond(
        &mut self,
        key: collections::ObjectKey,
        _: scheduling::Response,
    ) -> Answer<collections::Applied> {
        self.note(format!("respond {}", key.uid));
        Ok(collections::Applied {
            items: Vec::new(),
            not_notified: Vec::new(),
        })
    }

    fn invitations(&mut self, _: u32) -> Answer<Vec<scheduling::Invitation>> {
        Ok(vec![scheduling::Invitation {
            key: key("a"),
            title: "Planning".to_owned(),
            start: 0,
            organizer: "Grace".to_owned(),
        }])
    }

    fn addresses(&mut self, people: Vec<String>) -> Answer<Vec<String>> {
        self.note(format!("addresses {}", people.len()));
        Ok(people)
    }

    fn my_addresses(&mut self) -> Answer<Vec<String>> {
        Ok(vec!["principal:principals/users/ada".to_owned()])
    }

    fn free_busy(
        &mut self,
        people: Vec<String>,
        start: i64,
        end: i64,
    ) -> Answer<Vec<scheduling::PersonBusy>> {
        self.note(format!("busy {} {start} {end}", people.len()));
        Ok(vec![scheduling::PersonBusy {
            person: "3".to_owned(),
            name: "Grace".to_owned(),
            visible: true,
            spans: vec![scheduling::BusySpan {
                start,
                end,
                tentative: true,
            }],
        }])
    }
}
