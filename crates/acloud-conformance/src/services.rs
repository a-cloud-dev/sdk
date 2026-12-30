//! The other services: what a plugin asks is written down, the answers are fixed.

use wasmtime::component::Resource;

use crate::host::Journal;
use crate::host::bindings::acloud::platform::{
    blobs, directory, events, farewells, files, http_client, jobs, live, notifications,
    package_files, profiles, render, search, secrets, servers, types, webhooks,
};

type Answer<T> = Result<T, types::Error>;

fn blob(id: &str, name: &str) -> types::Blob {
    types::Blob {
        id: id.to_owned(),
        name: name.to_owned(),
        media_type: "text/plain".to_owned(),
        size: 2,
    }
}

fn entry(id: &str) -> files::Entry {
    files::Entry {
        id: id.to_owned(),
        kind: files::EntryKind::File,
        name: "a.txt".to_owned(),
        media_type: "text/plain".to_owned(),
        size: 2,
        version: "1".to_owned(),
        changed_at: 0,
        writable: true,
    }
}

fn about(subject: &types::Subject) -> String {
    format!("{} {}", subject.kind, subject.id)
}

impl Journal {
    pub(crate) fn note(&mut self, event: String) {
        self.events.push(event);
    }
}

impl types::Host for Journal {}

impl blobs::Host for Journal {
    fn get(&mut self, id: String) -> Answer<types::Blob> {
        Ok(blob(&id, "a.txt"))
    }

    fn read(&mut self, _: String, offset: u64, _: u32) -> Answer<Vec<u8>> {
        Ok(b"hi".get(offset as usize..).unwrap_or_default().to_vec())
    }

    fn keep(&mut self, id: String) -> Answer<()> {
        self.note(format!("keep {id}"));
        Ok(())
    }

    fn release(&mut self, id: String) -> Answer<()> {
        self.note(format!("release {id}"));
        Ok(())
    }
}

impl blobs::HostUpload for Journal {
    fn create(&mut self, name: String, _: String) -> Answer<Resource<blobs::Upload>> {
        self.note(format!("upload {name}"));
        Ok(Resource::new_own(1))
    }

    fn write(&mut self, _: Resource<blobs::Upload>, chunk: Vec<u8>) -> Answer<()> {
        self.note(format!("write {}", chunk.len()));
        Ok(())
    }

    fn finish(&mut self, _: Resource<blobs::Upload>) -> Answer<types::Blob> {
        Ok(blob("b1", "a.txt"))
    }

    fn drop(&mut self, _: Resource<blobs::Upload>) -> wasmtime::Result<()> {
        Ok(())
    }
}

impl files::Host for Journal {
    fn granted(&mut self, _: Option<String>, _: u32) -> Answer<files::FolderGrantPage> {
        Ok(files::FolderGrantPage {
            grants: Vec::new(),
            next: None,
        })
    }

    fn get(&mut self, _: String) -> Answer<files::Entry> {
        Err(types::Error::NotFound)
    }

    fn children(
        &mut self,
        _: Option<String>,
        _: Option<String>,
        _: u32,
    ) -> Answer<files::EntryPage> {
        Ok(files::EntryPage {
            entries: vec![entry("f1")],
            next: None,
        })
    }

    fn open(&mut self, id: String) -> Answer<types::Blob> {
        Ok(blob(&id, "a.txt"))
    }

    fn reading(&mut self, _: Option<String>) -> Answer<files::ReadingGrant> {
        Ok(files::ReadingGrant {
            state: files::ReadingState::Given,
            kinds: vec!["application/pdf".to_owned()],
            with_shared: false,
            since: Some(0),
        })
    }

    fn readers(&mut self, _: Option<String>, _: u32) -> Answer<files::ReaderPage> {
        Ok(files::ReaderPage {
            readers: Vec::new(),
            next: None,
        })
    }

    fn mine(
        &mut self,
        _: Option<String>,
        _: String,
        _: Option<String>,
        _: u32,
        _: bool,
    ) -> Answer<files::EntryPage> {
        Ok(files::EntryPage {
            entries: vec![entry("f1")],
            next: None,
        })
    }

    fn open_for(&mut self, _: String, id: String) -> Answer<types::Blob> {
        Ok(blob(&id, "a.txt"))
    }

    fn picture(&mut self, _: Option<String>, _: String) -> Answer<Vec<u8>> {
        Ok(Vec::new())
    }

    fn still(&mut self, _: Option<String>, ids: Vec<String>) -> Answer<Vec<String>> {
        Ok(ids)
    }

    fn changes(
        &mut self,
        _: Option<String>,
        _: Option<String>,
        _: u32,
    ) -> Answer<files::ChangePage> {
        Ok(files::ChangePage {
            changed: vec![entry("f1")],
            gone: Vec::new(),
            cursor: "1".to_owned(),
            more: false,
            anew: false,
        })
    }

    fn create(&mut self, _: String, name: String, blob: String) -> Answer<files::Entry> {
        self.note(format!("create {name} from {blob}"));
        Ok(entry("f2"))
    }

    fn set_preview(&mut self, id: String, picture: String, _: String) -> Answer<()> {
        self.note(format!("preview {id} from {picture}"));
        Ok(())
    }

    fn replace(
        &mut self,
        id: String,
        _: String,
        _: String,
        _: files::Keep,
    ) -> Answer<files::Entry> {
        Ok(entry(&id))
    }

    fn replace_end(
        &mut self,
        id: String,
        kept: u64,
        end: String,
        _: String,
        _: files::Keep,
    ) -> Answer<files::Entry> {
        self.note(format!("replace {id} after {kept} with {end}"));
        Ok(entry(&id))
    }
}

impl events::Host for Journal {
    fn publish(&mut self, name: String, subject: types::Subject) -> Answer<()> {
        self.note(format!("publish {name} {}", about(&subject)));
        Ok(())
    }
}

impl jobs::Host for Journal {
    fn enqueue(&mut self, job: jobs::Job) -> Answer<()> {
        self.note(format!("enqueue {} {}", job.name, job.input));
        Ok(())
    }

    fn cancel(&mut self, name: String, key: String) -> Answer<bool> {
        self.note(format!("cancel {name} {key}"));
        Ok(true)
    }
}

impl notifications::Host for Journal {
    fn send(
        &mut self,
        recipients: Vec<String>,
        notification: notifications::Notification,
    ) -> Answer<u32> {
        let count = recipients.len();
        let kind = notification.kind;
        let about = notification.about.len();
        self.note(format!("notify {kind} about {about} to {count}"));
        Ok(count as u32)
    }

    fn withdraw(&mut self, subject: types::Subject) -> Answer<()> {
        self.note(format!("withdraw {}", about(&subject)));
        Ok(())
    }
}

impl render::Host for Journal {
    fn document(
        &mut self,
        name: String,
        _: String,
        images: Vec<String>,
        _: render::Format,
    ) -> Answer<types::Blob> {
        self.note(format!("render {name} with {}", images.len()));
        Ok(blob("r1", &name))
    }
}

impl search::Host for Journal {
    fn put(&mut self, entries: Vec<search::Entry>) -> Answer<()> {
        self.note(format!("index {}", entries.len()));
        Ok(())
    }

    fn remove(&mut self, ids: Vec<String>) -> Answer<()> {
        self.note(format!("unindex {}", ids.join(",")));
        Ok(())
    }

    fn find(&mut self, _: String, _: Option<types::Subject>, _: u32) -> Answer<Vec<search::Hit>> {
        Ok(Vec::new())
    }

    fn sift(&mut self, _: String, _: Vec<String>) -> Answer<search::Sifted> {
        Ok(search::Sifted {
            matching: Vec::new(),
            not_matching: Vec::new(),
        })
    }

    fn newest(
        &mut self,
        _: String,
        _: Option<types::Subject>,
        _: Option<String>,
        _: u32,
    ) -> Answer<search::HitPage> {
        Ok(search::HitPage {
            hits: Vec::new(),
            next: None,
        })
    }
}

impl live::Host for Journal {
    fn changed(&mut self, subject: types::Subject) -> Answer<()> {
        self.note(format!("changed {}", about(&subject)));
        Ok(())
    }

    fn tell(&mut self, name: String, text: String) -> Answer<()> {
        self.note(format!("tell {name} {text}"));
        Ok(())
    }

    fn changed_all(&mut self, subjects: Vec<types::Subject>) -> Answer<()> {
        subjects
            .into_iter()
            .try_for_each(|subject| live::Host::changed(self, subject))
    }

    fn read(&mut self, subject: types::Subject) -> Answer<live::Document> {
        self.note(format!("read room {}", about(&subject)));
        Ok(live::Document {
            version: 1,
            snapshot: Some("state".to_owned()),
            snapshot_version: 1,
            snapshot_by: None,
            large: None,
        })
    }

    fn seed(&mut self, subject: types::Subject, _: String) -> Answer<bool> {
        self.note(format!("seed room {}", about(&subject)));
        Ok(true)
    }

    fn revert(&mut self, subject: types::Subject) -> Answer<bool> {
        self.note(format!("revert room {}", about(&subject)));
        Ok(true)
    }

    fn guard(
        &mut self,
        subject: types::Subject,
        read: Vec<Vec<live::Right>>,
        write: Vec<Vec<live::Right>>,
    ) -> Answer<()> {
        let (read, write) = (read.len(), write.len());
        self.note(format!("guard room {} {read} {write}", about(&subject)));
        Ok(())
    }

    fn clear(&mut self, subject: types::Subject) -> Answer<()> {
        self.note(format!("clear room {}", about(&subject)));
        Ok(())
    }
}

impl http_client::Host for Journal {
    fn send(&mut self, request: http_client::Request) -> Answer<http_client::Response> {
        self.note(format!("fetch {}", request.url));
        Ok(http_client::Response {
            status: 200,
            headers: Vec::new(),
            body: http_client::Content::Bytes(b"{}".to_vec()),
        })
    }
}

impl secrets::Host for Journal {
    fn set(&mut self, name: String, _: String, _: String) -> Answer<()> {
        self.note(format!("secret {name}"));
        Ok(())
    }

    fn set_mine(&mut self, name: String, _: String, _: String) -> Answer<()> {
        self.note(format!("secret of a person {name}"));
        Ok(())
    }

    fn is_set(&mut self, _: String) -> Answer<bool> {
        Ok(true)
    }

    fn remove(&mut self, name: String) -> Answer<()> {
        self.note(format!("forget {name}"));
        Ok(())
    }

    fn sign_jwt(&mut self, name: String, _: String) -> Answer<String> {
        self.note(format!("sign {name}"));
        Ok("a.b.c".to_owned())
    }

    fn sign(&mut self, name: String, _: Vec<u8>) -> Answer<Vec<u8>> {
        self.note(format!("sign bytes {name}"));
        Ok(b"signature".to_vec())
    }

    fn public_key(&mut self, _: String) -> Answer<String> {
        Ok("cHVibGlj".to_owned())
    }
}

impl webhooks::Host for Journal {
    fn open(&mut self, name: String, _: String) -> Answer<webhooks::Hook> {
        self.note(format!("hook {name}"));
        Ok(webhooks::Hook {
            url: "https://cloud.example.org/hooks/a/b".to_owned(),
            secret: "c".to_owned(),
        })
    }

    fn set_secret(&mut self, name: String, _: String, _: String) -> Answer<()> {
        self.note(format!("hook secret {name}"));
        Ok(())
    }

    fn close(&mut self, name: String, _: String) -> Answer<()> {
        self.note(format!("close hook {name}"));
        Ok(())
    }
}

impl servers::Host for Journal {
    fn list(&mut self, _: String) -> Answer<Vec<servers::Server>> {
        Ok(vec![servers::Server {
            host: "server.example.org".to_owned(),
            port: 443,
        }])
    }
}

impl farewells::Host for Journal {
    fn given_to(&mut self, event: String) -> Answer<farewells::Receiver> {
        self.note(format!("given-to {event}"));
        Ok(farewells::Receiver::Nobody)
    }

    fn things(&mut self, event: String, _: Option<String>, _: u32) -> Answer<farewells::ThingPage> {
        self.note(format!("things {event}"));
        let thing = farewells::Thing {
            kind: "note".to_owned(),
            id: "4".to_owned(),
            is_owned: true,
            shares: Vec::new(),
        };
        Ok(farewells::ThingPage {
            things: vec![thing],
            next: None,
        })
    }

    fn hand_over(&mut self, _: String, kind: String, id: String, to: String) -> Answer<()> {
        self.note(format!("hand-over {kind} {id} {to}"));
        Ok(())
    }

    fn unregister(&mut self, _: String, kind: String, id: String) -> Answer<()> {
        self.note(format!("farewell to {kind} {id}"));
        Ok(())
    }

    fn leave(&mut self, _: String, kind: String, id: String, left: farewells::Left) -> Answer<()> {
        self.note(format!("leave {kind} {id} {} {:?}", left.name, left.size));
        Ok(())
    }

    fn leave_later(&mut self, kind: String, id: String, left: farewells::Left) -> Answer<()> {
        self.note(format!("leave later {kind} {id} {}", left.name));
        Ok(())
    }

    fn new_owner(&mut self, event: String) -> Answer<Option<String>> {
        self.note(format!("new-owner {event}"));
        Ok(Some("9".to_owned()))
    }

    fn settled(&mut self, event: String) -> Answer<()> {
        self.note(format!("settled {event}"));
        Ok(())
    }
}

impl package_files::Host for Journal {
    fn list(&mut self, after: Option<String>, limit: u32) -> Answer<Vec<package_files::File>> {
        self.note(format!("package files {after:?} {limit}"));
        Ok(Vec::new())
    }

    fn get(&mut self, path: String) -> Answer<package_files::File> {
        Ok(package_files::File {
            path,
            size: 2,
            edition: "e1".to_owned(),
        })
    }

    fn read(&mut self, path: String, edition: String, offset: u64, length: u32) -> Answer<Vec<u8>> {
        self.note(format!("package read {path} {edition} {offset} {length}"));
        Ok(b"hi".get(offset as usize..).unwrap_or_default().to_vec())
    }
}

impl profiles::Host for Journal {
    fn allowed(&mut self, people: Vec<String>) -> Answer<Vec<Option<profiles::AllowedChanges>>> {
        self.note(format!("changeable {}", people.join(",")));
        Ok(vec![Some(profiles::AllowedChanges {
            title: true,
            department: false,
        })])
    }

    fn set_position(&mut self, person: String, change: profiles::PositionChange) -> Answer<()> {
        self.note(format!(
            "position {person} {:?} {:?}",
            change.title, change.department
        ));
        Ok(())
    }
}

impl directory::Host for Journal {
    fn find(&mut self, text: String, _: u32) -> Answer<Vec<directory::Party>> {
        Ok(vec![directory::Party {
            kind: directory::PartyKind::User,
            id: "3".to_owned(),
            name: text,
        }])
    }

    fn lookup(&mut self, parties: Vec<directory::PartyRef>) -> Answer<Vec<directory::Party>> {
        self.note(format!("lookup {}", parties.len()));
        Ok(Vec::new())
    }

    fn accounts(&mut self, people: Vec<String>) -> Answer<Vec<Option<String>>> {
        self.note(format!("accounts {}", people.join(" ")));
        Ok(people.iter().map(|_| None).collect())
    }

    fn time_zones(&mut self, people: Vec<String>) -> Answer<Vec<Option<String>>> {
        self.note(format!("time-zones {}", people.join(" ")));
        Ok(people.iter().map(|_| None).collect())
    }

    fn positions(&mut self, people: Vec<String>) -> Answer<Vec<Option<directory::Position>>> {
        self.note(format!("positions {}", people.join(",")));
        Ok(vec![Some(directory::Position {
            title: "Admiral".to_owned(),
            department: "Navy".to_owned(),
        })])
    }

    fn by_address(&mut self, addresses: Vec<String>) -> Answer<Vec<Option<directory::Party>>> {
        self.note(format!("by-address {}", addresses.join(" ")));
        Ok(addresses.iter().map(|_| None).collect())
    }

    fn members(
        &mut self,
        group: String,
        after: Option<String>,
        limit: u32,
    ) -> Answer<Vec<directory::Party>> {
        self.note(format!("members {group} {after:?} {limit}"));
        Ok(Vec::new())
    }
}
