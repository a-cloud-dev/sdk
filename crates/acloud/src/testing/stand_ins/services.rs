use super::{QueuedJob, Shared, StandIns};
use crate::blobs::Blob;
use crate::directory::Party;
use crate::fetch::{Request, Response};
use crate::files::{Entry, EntryKind, Listing};
use crate::host::{Answer, Fault, FaultKind, Services};
use crate::notifications::Notification;
use crate::render::Format;
use crate::sharing::Grantee;
use crate::testing::declared::Declared;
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

    fn later(&mut self, effect: impl FnOnce(&mut StandIns) + 'static) -> Answer<()> {
        self.with(|held| held.effect(effect))
    }
}

impl Services for Local {
    fn upload_start(&mut self, name: &str, media_type: &str) -> Answer<u64> {
        let mut held = self.0.borrow_mut();
        let upload = (name.to_owned(), media_type.to_owned(), Vec::new());
        held.uploads.push(upload);
        Ok(held.uploads.len() as u64 - 1)
    }

    fn upload_write(&mut self, upload: u64, chunk: &[u8]) -> Answer<()> {
        match self.0.borrow_mut().uploads.get_mut(upload as usize) {
            Some(found) => {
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
        let found = held.blobs.iter().find(|stored| stored.blob.id == id);
        found.map_or_else(missing, |stored| Ok(stored.blob.clone()))
    }

    fn blob_read(&mut self, id: &str, offset: u64, length: u32) -> Answer<Vec<u8>> {
        let held = self.0.borrow();
        let Some((bytes, _)) = held.blob(id) else {
            return missing();
        };
        let start = bytes.len().min(offset as usize);
        let end = bytes.len().min(start + length as usize);
        Ok(bytes[start..end].to_vec())
    }

    fn blob_keep(&mut self, id: &str) -> Answer<()> {
        self.keeping(id, true)
    }

    fn blob_release(&mut self, id: &str) -> Answer<()> {
        self.keeping(id, false)
    }

    fn file_get(&mut self, id: &str) -> Answer<Entry> {
        let held = self.0.borrow();
        let found = held.stored_file(id);
        let found = found.and_then(|file| held.seen(&held.acting, file));
        found.map_or_else(missing, Ok)
    }

    fn file_children(
        &mut self,
        folder: Option<&str>,
        after: Option<&str>,
        limit: u32,
    ) -> Answer<Listing> {
        if let Some(folder) = folder {
            self.file_get(folder)?;
        }
        let held = self.0.borrow();
        let inside = held.files.iter();
        let inside = inside.filter(|file| held.is_in(&held.acting, folder, file));
        let mut entries: Vec<Entry> = inside
            .filter_map(|file| held.seen(&held.acting, file))
            .skip_while(|entry| after.is_some_and(|after| entry.id != after))
            .skip(usize::from(after.is_some()))
            .collect();
        let more = entries.len() > limit as usize;
        entries.truncate(limit as usize);
        let next = entries.last().filter(|_| more).map(|last| last.id.clone());
        Ok(Listing { entries, next })
    }

    fn file_open(&mut self, id: &str) -> Answer<Blob> {
        self.file_get(id)?;
        let held = self.0.borrow();
        let blob = held.stored_file(id).map(|file| &file.blob);
        let found = held
            .blobs
            .iter()
            .find(|stored| Some(&stored.blob.id) == blob);
        found.map_or_else(missing, |stored| Ok(stored.blob.clone()))
    }

    fn file_create(&mut self, folder: Option<&str>, name: &str, blob: &str) -> Answer<Entry> {
        if let Some(folder) = folder {
            writable(&self.file_get(folder)?)?;
        }
        let content = self.blob_get(blob)?;
        self.with(|held| {
            let owner = held.owner_of(folder, &held.acting);
            held.new_entry(EntryKind::File, folder, name, (&content, owner))
        })
    }

    fn file_replace(&mut self, id: &str, blob: &str, version: &str) -> Answer<Entry> {
        writable(&self.file_get(id)?)?;
        let content = self.blob_get(blob)?;
        let mut held = self.0.borrow_mut();
        let Some(file) = held.files.iter_mut().find(|file| file.entry.id == id) else {
            return missing();
        };
        if file.entry.version != version {
            return Err(Fault::new(FaultKind::Conflict, "the file was changed"));
        }
        file.entry.version = format!("{version}+");
        file.entry.size = content.size;
        file.entry.changed_at = Timestamp::now();
        file.blob = content.id;
        Ok(file.entry.clone())
    }

    fn publish(&mut self, name: &str, about: &Subject) -> Answer<()> {
        let event = (name.to_owned(), about.clone());
        self.later(|held| held.events.push(event))
    }

    fn enqueue(
        &mut self,
        name: &str,
        input: &str,
        run_at: Option<Timestamp>,
        key: Option<&str>,
    ) -> Answer<()> {
        let job = QueuedJob {
            name: name.to_owned(),
            input: input.to_owned(),
            run_at,
            key: key.map(str::to_owned),
        };
        self.later(|held| {
            if job.key.is_some() {
                held.jobs
                    .retain(|other| (&other.name, &other.key) != (&job.name, &job.key));
            }
            held.jobs.push(job);
        })
    }

    fn cancel(&mut self, name: &str, key: &str) -> Answer<bool> {
        let (name, key) = (name.to_owned(), Some(key.to_owned()));
        let is_it = move |job: &QueuedJob| job.name == name && job.key == key;
        let found = self.0.borrow().jobs.iter().any(&is_it);
        self.later(move |held| held.jobs.retain(|job| !is_it(job)))?;
        Ok(found)
    }

    fn notify(&mut self, to: &[String], notification: &Notification) -> Answer<u32> {
        self.declared(|declared| declared.notification(notification))?;
        let told = self.0.borrow().who_may_be_told(&notification.about, to)?;
        let count = u32::try_from(told.len()).unwrap_or(u32::MAX);
        if told.is_empty() {
            return Ok(0);
        }
        let sent = (told, notification.clone());
        self.later(|held| held.notifications.push(sent))?;
        Ok(count)
    }

    fn withdraw(&mut self, about: &Subject) -> Answer<()> {
        let about = about.clone();
        self.later(move |held| {
            held.notifications
                .retain(|(_, sent)| !sent.about.contains(&about))
        })
    }

    fn search_put(&mut self, entries: &[search::Entry]) -> Answer<()> {
        let entries = entries.to_vec();
        self.later(|held| {
            let entries = entries.into_iter().map(|entry| (entry.id.clone(), entry));
            held.search.extend(entries);
        })
    }

    fn search_remove(&mut self, ids: &[String]) -> Answer<()> {
        let ids = ids.to_vec();
        self.later(move |held| held.search.retain(|id, _| !ids.contains(id)))
    }

    fn changed(&mut self, about: &Subject) -> Answer<()> {
        let about = about.clone();
        self.later(|held| held.changes.push(about))
    }

    fn send(&mut self, request: Request) -> Answer<Response> {
        self.declared(|declared| declared.request(&request))?;
        let mut held = self.0.borrow_mut();
        let found = held.answers.iter().rev();
        let found = found
            .filter(|(url, _)| request.url.starts_with(url.as_str()))
            .map(|(_, response)| response.clone())
            .next();
        held.requests.push(request);
        found.map_or_else(
            || {
                let message = "say what this address answers with stand_ins().answer";
                Err(Fault::new(FaultKind::Unavailable, message))
            },
            Ok,
        )
    }

    fn secret_set(&mut self, name: &str, value: &str, _server: &str) -> Answer<()> {
        self.declared(|declared| declared.secret(name))?;
        let (name, value) = (name.to_owned(), value.to_owned());
        self.with(|held| {
            held.secrets.insert(name, value);
        })
    }

    fn secret_is_set(&mut self, name: &str) -> Answer<bool> {
        self.declared(|declared| declared.secret(name))?;
        self.with(|held| held.secrets.contains_key(name))
    }

    fn secret_remove(&mut self, name: &str) -> Answer<()> {
        self.declared(|declared| declared.secret(name))?;
        self.with(|held| {
            held.secrets.remove(name);
        })
    }

    fn find(&mut self, text: &str, limit: u32) -> Answer<Vec<Party>> {
        let wanted = text.to_lowercase();
        let mut found = self.named(|party| party.name.to_lowercase().contains(&wanted))?;
        found.truncate(limit as usize);
        Ok(found)
    }

    fn party_lookup(&mut self, parties: &[Grantee]) -> Answer<Vec<Party>> {
        self.named(|party| parties.contains(&party.grantee()))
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
    fn named(&mut self, wanted: impl Fn(&Party) -> bool) -> Answer<Vec<Party>> {
        self.with(|held| held.people.iter().filter(|p| wanted(p)).cloned().collect())
    }

    fn keeping(&mut self, id: &str, kept: bool) -> Answer<()> {
        let mut held = self.0.borrow_mut();
        let found = held.blobs.iter_mut().find(|stored| stored.blob.id == id);
        found.map_or_else(missing, |stored| {
            stored.kept = kept;
            Ok(())
        })
    }
}

fn writable(entry: &Entry) -> Answer<()> {
    if entry.writable {
        Ok(())
    } else {
        Err(Fault::new(FaultKind::Denied, ""))
    }
}
