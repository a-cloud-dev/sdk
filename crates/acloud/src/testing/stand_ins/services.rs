use super::limits;
use super::outside::secret_name;
use super::sizes;
use super::telling::require_seen;
use super::{Asker, Kept, QueuedJob, Shared, StandIns, signing_in};
use crate::__private::{DeclaredEvent, DeclaredJob};
use crate::blobs::Blob;
use crate::directory::{Party, Position};
use crate::farewell::{GivenTo, Thing};
use crate::fetch::{Reply, Request};
use crate::files::{Changes, Entry, Grants, Keep, Listing, Part, Readers, Reading};
use crate::host::{Answer, Fault, FaultKind, Services};
use crate::identity::Standing;
use crate::notifications::Notification;
use crate::package::File;
use crate::profiles::Changeable;
use crate::render::Format;
use crate::search::{Found, Hit, Sifted};
use crate::sharing::{Grantee, LiveDocument, Resource, Right};
use crate::testing::declared::{Declared, of_another};
use crate::{Subject, Timestamp, search};

pub(crate) struct Local(pub(crate) Shared);

fn missing<T>() -> Answer<T> {
    Err(Fault::new(FaultKind::NotFound, "no such thing in the test"))
}

impl Local {
    fn declared(&self, check: impl FnOnce(&Declared) -> Answer<()>) -> Answer<()> {
        self.0.borrow().declared.as_ref().map_or(Ok(()), check)
    }

    fn with<T>(&mut self, run: impl FnOnce(&mut StandIns) -> T) -> Answer<T> {
        Ok(run(&mut self.0.borrow_mut()))
    }

    fn later(&mut self, bytes: usize, effect: impl FnOnce(&mut StandIns) + 'static) -> Answer<()> {
        self.0.borrow_mut().effect(bytes, effect)
    }

    fn keep_secret(
        &mut self,
        name: &str,
        value: &str,
        server: &str,
        person: Option<String>,
    ) -> Answer<()> {
        let place = signing_in::place(server);
        if place.is_none() {
            self.declared(|declared| declared.typed(name))?;
        }
        self.declared(|declared| declared.typed_key(name))?;
        self.declared(|declared| declared.kept(name, server))?;
        if let Some((reach, host, port)) = &place {
            self.declared(|declared| declared.reaches(reach, host, *port))?;
        } else if !server.is_empty() {
            let entered = self.0.borrow().entered_addresses();
            let hosts: Vec<&str> = entered.iter().map(String::as_str).collect();
            self.declared(|declared| declared.server(server, &hosts))?;
        }
        let bytes = sizes::secret(name, value, server, person.as_deref());
        self.later(bytes, |_| {})?;
        let server = place.map_or_else(|| server.to_owned(), signing_in::address);
        let kept = Kept { server, person };
        self.0.borrow_mut().set_secret(name, value, kept)
    }
}

impl Services for Local {
    fn upload_start(&mut self, name: &str, media_type: &str) -> Answer<u64> {
        limits::blob_labels(name, media_type)?;
        let mut held = self.0.borrow_mut();
        let upload = (name.to_owned(), media_type.to_owned(), Vec::new());
        held.uploads.push(upload);
        Ok(held.uploads.len() as u64 - 1)
    }

    fn upload_write(&mut self, upload: u64, chunk: &[u8]) -> Answer<()> {
        match self.0.borrow_mut().uploads.get_mut(upload as usize) {
            Some(found) => {
                limits::blob_size(found.2.len() + chunk.len())?;
                found.2.extend_from_slice(chunk);
                Ok(())
            }
            None => missing(),
        }
    }

    fn upload_finish(&mut self, upload: u64) -> Answer<Blob> {
        let mut held = self.0.borrow_mut();
        let Some((name, media_type, bytes)) = held.uploads.get(upload as usize).cloned() else {
            return missing();
        };
        Ok(held.new_blob(&name, &media_type, bytes))
    }

    fn blob_get(&mut self, id: &str) -> Answer<Blob> {
        let held = self.0.borrow();
        held.own_blob(id).map(|stored| stored.blob.clone())
    }

    fn blob_read(&mut self, id: &str, offset: u64, length: u32) -> Answer<Vec<u8>> {
        let held = self.0.borrow();
        let bytes = &held.own_blob(id)?.bytes;
        let start = bytes.len().min(offset as usize);
        let end = bytes.len().min(start + length.min(limits::READ) as usize);
        Ok(bytes[start..end].to_vec())
    }

    fn blob_keep(&mut self, id: &str) -> Answer<()> {
        self.keeping(id, true)
    }

    fn blob_release(&mut self, id: &str) -> Answer<()> {
        self.keeping(id, false)
    }

    fn package_get(&mut self, path: &str) -> Answer<File> {
        self.0.borrow().package_file(path)
    }

    fn package_list(&mut self, after: Option<&str>, limit: u32) -> Answer<Vec<File>> {
        self.0.borrow().package_page(after, limit)
    }

    fn package_read(
        &mut self,
        path: &str,
        edition: &str,
        offset: u64,
        length: u32,
    ) -> Answer<Vec<u8>> {
        let held = self.0.borrow();
        held.package_bytes((path, edition), offset, length)
    }

    fn file_get(&mut self, id: &str) -> Answer<Entry> {
        self.0.borrow().file(id)
    }

    fn file_children(
        &mut self,
        folder: Option<&str>,
        after: Option<&str>,
        limit: u32,
    ) -> Answer<Listing> {
        self.0.borrow().file_children(folder, (after, limit))
    }

    fn file_reading(&mut self, person: Option<&str>) -> Answer<Reading> {
        self.0.borrow().reading(person)
    }

    fn file_readers(&mut self, _after: Option<&str>, _limit: u32) -> Answer<Readers> {
        self.0.borrow().readers()
    }

    fn file_mine(&mut self, person: Option<&str>, part: Part<'_>) -> Answer<Listing> {
        self.0.borrow().mine(person, part)
    }

    fn file_open_for(&mut self, person: &str, id: &str) -> Answer<Blob> {
        self.0.borrow_mut().open_for(person, id)
    }

    fn file_picture(&mut self, person: Option<&str>, id: &str) -> Answer<Vec<u8>> {
        self.0.borrow().picture(person, id)
    }

    fn file_still(&mut self, person: Option<&str>, ids: &[String]) -> Answer<Vec<String>> {
        self.0.borrow().still(person, ids)
    }

    fn file_changes(
        &mut self,
        person: Option<&str>,
        cursor: Option<&str>,
        limit: u32,
    ) -> Answer<Changes> {
        self.0.borrow_mut().changes(person, (cursor, limit))
    }

    fn file_granted(&mut self, after: Option<&str>, limit: u32) -> Answer<Grants> {
        Ok(self.0.borrow().file_granted(after, limit))
    }

    fn file_open(&mut self, id: &str) -> Answer<Blob> {
        self.0.borrow_mut().open_file(id)
    }

    fn file_create(&mut self, folder: &str, name: &str, blob: &str) -> Answer<Entry> {
        self.0.borrow_mut().create_file(folder, name, blob)
    }

    fn file_replace(&mut self, id: &str, blob: &str, version: &str, keep: Keep) -> Answer<Entry> {
        self.0.borrow_mut().replace_file(id, blob, (version, keep))
    }

    fn file_replace_end(
        &mut self,
        id: &str,
        content: (u64, &str),
        terms: (&str, Keep),
    ) -> Answer<Entry> {
        self.0.borrow_mut().replace_file_end(id, content, terms)
    }

    fn file_set_preview(&mut self, id: &str, picture: &str, version: &str) -> Answer<()> {
        self.0.borrow_mut().set_file_preview(id, picture, version)
    }

    fn publish(&mut self, name: &str, about: &Subject) -> Answer<()> {
        limits::name(name)?;
        limits::subject(about)?;
        declared_event(name)?;
        let event = (name.to_owned(), about.clone());
        let bytes = sizes::published(name, about);
        self.later(bytes, |held| held.events.push(event))
    }

    fn enqueue(
        &mut self,
        name: &str,
        input: &str,
        run_at: Option<Timestamp>,
        key: Option<&str>,
    ) -> Answer<()> {
        limits::name(name)?;
        declared_job(name)?;
        let waiting = self.0.borrow().jobs.len();
        limits::job(input, key, waiting)?;
        let bytes = sizes::job(name, input, key);
        let job = QueuedJob {
            name: name.to_owned(),
            input: input.to_owned(),
            run_at,
            key: key.map(str::to_owned),
            by_assistant: self.0.borrow().asker == Asker::Assistant,
        };
        self.later(bytes, |held| {
            if job.key.is_some() {
                let slot = (&job.name, &job.key, job.by_assistant);
                held.jobs
                    .retain(|other| (&other.name, &other.key, other.by_assistant) != slot);
            }
            held.jobs.push(job);
        })
    }

    fn cancel(&mut self, name: &str, key: &str) -> Answer<bool> {
        limits::name(name)?;
        limits::id(key)?;
        let bytes = sizes::cancel(name, key);
        let (name, key) = (name.to_owned(), Some(key.to_owned()));
        let by_assistant = self.0.borrow().asker == Asker::Assistant;
        let is_it = move |job: &QueuedJob| {
            job.name == name && job.key == key && job.by_assistant == by_assistant
        };
        let found = self.0.borrow().jobs.iter().any(&is_it);
        self.later(bytes, move |held| held.jobs.retain(|job| !is_it(job)))?;
        Ok(found)
    }

    fn notify(&mut self, to: &[String], notification: &Notification) -> Answer<u32> {
        self.declared(|declared| declared.notification(notification))?;
        limits::notification(to, notification)?;
        let to = self.0.borrow().recipients(to, &notification.about)?;
        let count = u32::try_from(to.len()).unwrap_or(u32::MAX);
        if to.is_empty() {
            return Ok(0);
        }
        let bytes = {
            let held = self.0.borrow();
            let title = held.declared.as_ref().map_or_else(
                || notification.kind.clone(),
                |declared| declared.title(notification),
            );
            sizes::notification(&held.plugin, &title, &to, notification)
        };
        let sent = (to, notification.clone());
        self.later(bytes, |held| held.notifications.push(sent))?;
        Ok(count)
    }

    fn withdraw(&mut self, about: &Subject) -> Answer<()> {
        limits::subject(about)?;
        let bytes = sizes::withdraw(about);
        let about = about.clone();
        self.later(bytes, move |held| {
            held.notifications
                .retain(|(_, sent)| !sent.about.contains(&about))
        })
    }

    fn search_put(&mut self, entries: &[search::Entry]) -> Answer<()> {
        for entry in entries {
            require_seen(&entry.about)?;
        }
        entries.iter().try_for_each(|entry| {
            limits::entry(entry)?;
            let bytes = sizes::entry(&self.0.borrow().plugin, entry);
            let entry = entry.clone();
            self.later(bytes, |held| {
                held.search.insert(entry.id.clone(), entry);
            })
        })
    }

    fn search_find(
        &mut self,
        query: &str,
        about: Option<&Subject>,
        limit: u32,
    ) -> Answer<Vec<Hit>> {
        self.0.borrow().find_entries(query, about, limit)
    }

    fn search_newest(
        &mut self,
        query: &str,
        about: Option<&Subject>,
        after: Option<&str>,
        limit: u32,
    ) -> Answer<Found> {
        self.0.borrow().newest_entries(query, about, after, limit)
    }

    fn search_sift(&mut self, query: &str, ids: &[String]) -> Answer<Sifted> {
        self.0.borrow().sifted_entries(query, ids)
    }

    fn search_remove(&mut self, ids: &[String]) -> Answer<()> {
        ids.iter().try_for_each(|id| {
            limits::id(id)?;
            let id = id.clone();
            self.later(sizes::removal(&id), move |held| {
                held.search.remove(&id);
            })
        })
    }

    fn changed(&mut self, about: &Subject) -> Answer<()> {
        limits::subject(about)?;
        let bytes = sizes::changed(about);
        let about = about.clone();
        self.later(bytes, |held| held.changes.push(about))
    }

    fn tell(&mut self, name: &str, text: &str) -> Answer<()> {
        limits::news(name, text)?;
        let (name, text) = (name.to_owned(), text.to_owned());
        self.later(sizes::told(&name, &text), move |held| {
            held.network.tell(&name, &text);
        })
    }

    fn live_read(&mut self, about: &Resource) -> Answer<(LiveDocument, Option<Blob>)> {
        self.0.borrow_mut().live_read(about)
    }

    fn live_seed(&mut self, about: &Resource, blob: &str) -> Answer<bool> {
        self.0.borrow_mut().live_seed(about, blob)
    }

    fn live_revert(&mut self, about: &Resource) -> Answer<bool> {
        self.0.borrow_mut().live_revert(about)
    }

    fn live_guard(
        &mut self,
        about: &Resource,
        read: &[Vec<Right>],
        write: &[Vec<Right>],
    ) -> Answer<()> {
        self.0.borrow_mut().live_guard(about, read, write)
    }

    fn live_clear(&mut self, about: &Resource) -> Answer<()> {
        self.0.borrow_mut().live_clear(about)
    }

    fn send(&mut self, request: Request) -> Answer<Reply> {
        let entered = self.0.borrow().entered();
        let hosts: Vec<&str> = entered.iter().map(|(host, _)| host.as_str()).collect();
        self.declared(|declared| declared.request(&request, &hosts))?;
        self.0.borrow_mut().send(request)
    }

    fn secret_set(&mut self, name: &str, value: &str, server: &str) -> Answer<()> {
        self.keep_secret(name, value, server, None)
    }

    fn secret_set_mine(&mut self, name: &str, value: &str, server: &str) -> Answer<()> {
        let held = self.0.borrow();
        if held.background {
            return Err(Fault::new(FaultKind::Denied, ""));
        }
        let person = held.acting.clone();
        drop(held);
        self.declared(|declared| declared.of_a_person(name))?;
        self.keep_secret(name, value, server, Some(person))
    }

    fn secret_is_set(&mut self, name: &str) -> Answer<bool> {
        self.declared(|declared| declared.secret(name))?;
        secret_name(name)?;
        self.with(|held| held.secrets.contains_key(name))
    }

    fn secret_remove(&mut self, name: &str) -> Answer<()> {
        self.declared(|declared| declared.secret(name))?;
        secret_name(name)?;
        let held = self.0.borrow();
        let by = (!held.background).then(|| held.acting.clone());
        let owner = held.secret_servers.get(name).map(|one| one.person.clone());
        drop(held);
        if owner
            .flatten()
            .is_some_and(|owner| by.as_ref().is_some_and(|by| *by != owner))
        {
            return Err(of_another());
        }
        self.later(sizes::secret_removal(name, by.as_deref()), |_| {})?;
        self.with(|held| {
            held.secrets.remove(name);
            held.secret_servers.remove(name);
        })
    }

    fn secret_sign(&mut self, name: &str, claims: &str) -> Answer<String> {
        self.declared(|declared| declared.secret(name))?;
        self.declared(|declared| declared.typed_key(name))?;
        self.0.borrow().signed(name, claims)
    }

    fn secret_sign_bytes(&mut self, name: &str, content: &[u8]) -> Answer<Vec<u8>> {
        self.declared(|declared| declared.own_key(name))?;
        self.0.borrow().sign_bytes(name, content)
    }

    fn secret_public_key(&mut self, name: &str) -> Answer<String> {
        self.declared(|declared| declared.own_key(name))?;
        self.with(|held| held.own_key(name))
    }

    fn servers(&mut self, name: &str) -> Answer<Vec<(String, u16)>> {
        self.declared(|declared| declared.takes_many(name).map(drop))?;
        self.with(|held| held.servers.get(name).cloned().unwrap_or_default())
    }

    fn hook_open(&mut self, name: &str, about: &str) -> Answer<(String, String)> {
        self.declared(|declared| declared.webhook(name))?;
        self.with(|held| held.open_hook(name, about))
    }

    fn hook_set_secret(&mut self, name: &str, about: &str, secret: &str) -> Answer<()> {
        self.declared(|declared| declared.webhook(name))?;
        self.0.borrow_mut().set_hook_secret(name, about, secret)
    }

    fn hook_close(&mut self, name: &str, about: &str) -> Answer<()> {
        self.declared(|declared| declared.webhook(name))?;
        let key = (name.to_owned(), about.to_owned());
        self.with(|held| {
            held.webhooks.remove(&key);
        })
    }

    fn find(&mut self, text: &str, limit: u32) -> Answer<Vec<Party>> {
        self.person()?;
        limits::directory_text(text)?;
        let wanted = text.to_lowercase();
        let mut found = self.named(|party| party.name.to_lowercase().contains(&wanted))?;
        found.truncate(limit.min(limits::FOUND) as usize);
        Ok(found)
    }

    fn party_lookup(&mut self, parties: &[Grantee]) -> Answer<Vec<Party>> {
        self.person()?;
        limits::lookup(parties.len())?;
        self.named(|party| parties.contains(&party.grantee()))
    }

    fn accounts(&mut self, people: &[String]) -> Answer<Vec<Option<String>>> {
        self.person()?;
        limits::lookup(people.len())?;
        self.with(|held| people.iter().map(|id| held.account_of(id)).collect())
    }

    fn positions(&mut self, people: &[String]) -> Answer<Vec<Option<Position>>> {
        limits::lookup(people.len())?;
        self.with(|held| people.iter().map(|id| held.position_shown(id)).collect())
    }

    fn changeable(&mut self, people: &[String]) -> Answer<Vec<Option<Changeable>>> {
        limits::lookup(people.len())?;
        let held = self.0.borrow();
        people.iter().map(|id| held.changeable(id)).collect()
    }

    fn set_position(
        &mut self,
        person: &str,
        title: Option<&str>,
        department: Option<&str>,
    ) -> Answer<()> {
        let mut held = self.0.borrow_mut();
        held.change_position(person, title, department)
    }

    fn time_zones(&mut self, people: &[String]) -> Answer<Vec<Option<String>>> {
        limits::lookup(people.len())?;
        self.with(|held| people.iter().map(|id| held.zone_shown(id)).collect())
    }

    fn standing_of(&mut self, people: &[String]) -> Answer<Vec<Standing>> {
        if !self.0.borrow().background {
            let message = "only a job or an event asks for the standing of people";
            return Err(Fault::new(FaultKind::Denied, message));
        }
        limits::asked_people(people.len())?;
        self.with(|held| people.iter().map(|id| held.standing_of(id)).collect())
    }

    fn given_to(&mut self, _event: &str) -> Answer<GivenTo> {
        self.0.borrow().given_to()
    }

    fn things_left(
        &mut self,
        _event: &str,
        after: Option<&str>,
        limit: u32,
    ) -> Answer<(Vec<Thing>, Option<String>)> {
        self.0.borrow().things_left(after, limit)
    }

    fn hand_over(&mut self, _event: &str, thing: (&str, &str), person: &str) -> Answer<()> {
        self.0.borrow_mut().hand_over(thing.0, thing.1, person)
    }

    fn let_go(&mut self, _event: &str, thing: (&str, &str)) -> Answer<()> {
        self.0.borrow_mut().let_go(thing.0, thing.1)
    }

    fn leave(
        &mut self,
        _event: &str,
        thing: (&str, &str),
        name: &str,
        size: Option<u64>,
    ) -> Answer<()> {
        self.0.borrow_mut().leave(thing, name, size)
    }

    fn leave_later(&mut self, thing: (&str, &str), name: &str, size: Option<u64>) -> Answer<()> {
        self.0.borrow_mut().leave_later(thing, name, size)
    }

    fn new_owner(&mut self, _event: &str) -> Answer<Option<String>> {
        self.0.borrow().new_owner()
    }

    fn settled(&mut self, _event: &str) -> Answer<()> {
        self.0.borrow_mut().settled()
    }

    fn by_address(&mut self, addresses: &[String]) -> Answer<Vec<Option<Party>>> {
        self.person()?;
        limits::lookup(addresses.len())?;
        self.with(|held| addresses.iter().map(|one| held.at_address(one)).collect())
    }

    fn members(&mut self, group: &str, after: Option<&str>, limit: u32) -> Answer<Vec<Party>> {
        self.0.borrow().members_of(group, after, limit)
    }

    fn render(
        &mut self,
        name: &str,
        content: &str,
        images: &[String],
        format: Format,
    ) -> Answer<Blob> {
        for image in images {
            self.blob_get(image)?;
        }
        self.with(|held| {
            let name = format!("{name}.{}", format.extension());
            held.new_blob(&name, format.media_type(), content.as_bytes().to_vec())
        })
    }
}

impl Local {
    /// A job and an event handler have no person to ask for.
    fn person(&self) -> Answer<()> {
        if self.0.borrow().background {
            let message = "only a person looks into the directory";
            return Err(Fault::new(FaultKind::Denied, message));
        }
        Ok(())
    }

    fn named(&mut self, wanted: impl Fn(&Party) -> bool) -> Answer<Vec<Party>> {
        self.with(|held| held.people.iter().filter(|p| wanted(p)).cloned().collect())
    }

    /// Keeping and giving back happen when the changes are saved.
    fn keeping(&mut self, id: &str, kept: bool) -> Answer<()> {
        let bytes = {
            let held = self.0.borrow();
            let found = held.own_blob(id)?;
            if kept && found.borrowed {
                let message = "the content of a file or message is not yours to keep";
                return Err(Fault::new(FaultKind::Denied, message));
            }
            if kept {
                sizes::keep(id, found.bytes.len())
            } else {
                sizes::release(id)
            }
        };
        let id = id.to_owned();
        self.later(bytes, move |held| {
            let mut all = held.blobs.iter_mut();
            if let Some(stored) = all.find(|stored| stored.blob.id == id) {
                stored.kept = kept;
            }
        })
    }
}

/// The server takes only what the manifest names, and the manifest names what
/// the code declares.
fn declared_event(name: &str) -> Answer<()> {
    let mut all = inventory::iter::<DeclaredEvent>.into_iter();
    if all.any(|event| event.0 == name) {
        return Ok(());
    }
    let message = format!("declare the event {name} with #[acloud::event]");
    Err(Fault::new(FaultKind::Invalid, message))
}

fn declared_job(name: &str) -> Answer<()> {
    let mut all = inventory::iter::<DeclaredJob>.into_iter();
    if all.any(|job| job.0 == name) {
        return Ok(());
    }
    let message = format!("declare the job {name} in a module marked #[acloud::jobs]");
    Err(Fault::new(FaultKind::Invalid, message))
}
