//! Address books: written down, with fixed answers.

use crate::host::Journal;
use crate::host::bindings::acloud::platform::{collections, types};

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
        name: name.to_owned(),
        description: String::new(),
        color: "#000000".to_owned(),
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
        data: "data".to_owned(),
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
    fn all(&mut self) -> Answer<Vec<collections::Collection>> {
        Ok(vec![collection("Contacts")])
    }

    fn create(&mut self, details: collections::Details) -> Answer<collections::Collection> {
        self.note(format!("new address book {}", details.name));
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
            title: "Grace".to_owned(),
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

    fn changes(&mut self, _: String, _: Option<String>, _: u32) -> Answer<collections::Delta> {
        Ok(collections::Delta {
            changed: vec![object("a")],
            removed: vec!["b".to_owned()],
            token: "t2".to_owned(),
            more: false,
        })
    }

    fn apply(
        &mut self,
        operations: Vec<collections::Operation>,
    ) -> Answer<Vec<collections::Written>> {
        for operation in &operations {
            self.note(match operation {
                collections::Operation::Put(put) => format!("put {}", put.key.uid),
                collections::Operation::Remove(gone) => format!("remove {}", gone.key.uid),
                collections::Operation::Move(moved) => {
                    format!("move {} to {}", moved.key.uid, moved.target)
                }
            });
        }
        Ok(Vec::new())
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
