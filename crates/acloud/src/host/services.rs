//! What the services need from the server, outside of it.

use serde::Serialize;

use super::native::{Answer, not_offered, refuse_reading, with};
use crate::blobs::Blob;
use crate::directory::{Party, Position};
use crate::farewell::{GivenTo, Thing};
use crate::fetch::{Reply, Request};
use crate::files::{Changes, Entry, Grants, Keep, Listing, Part, Readers, Reading};
use crate::http::Method;
use crate::identity::Standing;
use crate::notifications::Notification;
use crate::package::File;
use crate::profiles::Changeable;
use crate::render::Format;
use crate::search::{Entry as SearchEntry, Found, Hit, Sifted};
use crate::sharing::{Grantee, LiveDocument, Resource, Right};
use crate::{Subject, Timestamp};

/// Stands in for the services of the server. See `acloud::testing`.
///
/// What is not implemented answers that it is not offered.
pub trait Services {
    fn upload_start(&mut self, _name: &str, _media_type: &str) -> Answer<u64> {
        not_offered()
    }
    fn upload_write(&mut self, _upload: u64, _chunk: &[u8]) -> Answer<()> {
        not_offered()
    }
    fn upload_finish(&mut self, _upload: u64) -> Answer<Blob> {
        not_offered()
    }
    fn blob_get(&mut self, _id: &str) -> Answer<Blob> {
        not_offered()
    }
    fn blob_read(&mut self, _id: &str, _offset: u64, _length: u32) -> Answer<Vec<u8>> {
        not_offered()
    }
    fn blob_keep(&mut self, _id: &str) -> Answer<()> {
        not_offered()
    }
    fn blob_release(&mut self, _id: &str) -> Answer<()> {
        not_offered()
    }
    fn package_get(&mut self, _path: &str) -> Answer<File> {
        not_offered()
    }
    fn package_list(&mut self, _after: Option<&str>, _limit: u32) -> Answer<Vec<File>> {
        not_offered()
    }
    fn package_read(
        &mut self,
        _path: &str,
        _edition: &str,
        _offset: u64,
        _length: u32,
    ) -> Answer<Vec<u8>> {
        not_offered()
    }
    fn file_get(&mut self, _id: &str) -> Answer<Entry> {
        not_offered()
    }
    fn file_children(
        &mut self,
        _folder: Option<&str>,
        _after: Option<&str>,
        _limit: u32,
    ) -> Answer<Listing> {
        not_offered()
    }
    fn file_granted(&mut self, _after: Option<&str>, _limit: u32) -> Answer<Grants> {
        not_offered()
    }
    fn file_open(&mut self, _id: &str) -> Answer<Blob> {
        not_offered()
    }
    fn file_reading(&mut self, _person: Option<&str>) -> Answer<Reading> {
        not_offered()
    }
    fn file_readers(&mut self, _after: Option<&str>, _limit: u32) -> Answer<Readers> {
        not_offered()
    }
    fn file_mine(&mut self, _person: Option<&str>, _part: Part<'_>) -> Answer<Listing> {
        not_offered()
    }
    fn file_open_for(&mut self, _person: &str, _id: &str) -> Answer<Blob> {
        not_offered()
    }
    fn file_picture(&mut self, _person: Option<&str>, _id: &str) -> Answer<Vec<u8>> {
        not_offered()
    }
    fn file_still(&mut self, _person: Option<&str>, _ids: &[String]) -> Answer<Vec<String>> {
        not_offered()
    }
    fn file_changes(
        &mut self,
        _person: Option<&str>,
        _cursor: Option<&str>,
        _limit: u32,
    ) -> Answer<Changes> {
        not_offered()
    }
    fn file_create(&mut self, _folder: &str, _name: &str, _blob: &str) -> Answer<Entry> {
        not_offered()
    }
    fn file_replace(
        &mut self,
        _id: &str,
        _blob: &str,
        _version: &str,
        _keep: Keep,
    ) -> Answer<Entry> {
        not_offered()
    }
    fn file_replace_end(
        &mut self,
        _id: &str,
        _content: (u64, &str),
        _terms: (&str, Keep),
    ) -> Answer<Entry> {
        not_offered()
    }
    fn file_set_preview(&mut self, _id: &str, _picture: &str, _version: &str) -> Answer<()> {
        not_offered()
    }
    fn publish(&mut self, _name: &str, _about: &Subject) -> Answer<()> {
        not_offered()
    }
    fn enqueue(
        &mut self,
        _name: &str,
        _input: &str,
        _run_at: Option<Timestamp>,
        _key: Option<&str>,
    ) -> Answer<()> {
        not_offered()
    }
    fn cancel(&mut self, _name: &str, _key: &str) -> Answer<bool> {
        not_offered()
    }
    fn notify(&mut self, _to: &[String], _notification: &Notification) -> Answer<u32> {
        not_offered()
    }
    fn withdraw(&mut self, _about: &Subject) -> Answer<()> {
        not_offered()
    }
    fn search_put(&mut self, _entries: &[SearchEntry]) -> Answer<()> {
        not_offered()
    }
    fn search_find(
        &mut self,
        _query: &str,
        _about: Option<&Subject>,
        _limit: u32,
    ) -> Answer<Vec<Hit>> {
        not_offered()
    }
    fn search_newest(
        &mut self,
        _query: &str,
        _about: Option<&Subject>,
        _after: Option<&str>,
        _limit: u32,
    ) -> Answer<Found> {
        not_offered()
    }
    fn search_sift(&mut self, _query: &str, _ids: &[String]) -> Answer<Sifted> {
        not_offered()
    }
    fn search_remove(&mut self, _ids: &[String]) -> Answer<()> {
        not_offered()
    }
    fn changed(&mut self, _about: &Subject) -> Answer<()> {
        not_offered()
    }
    fn tell(&mut self, _name: &str, _text: &str) -> Answer<()> {
        not_offered()
    }

    fn changed_all(&mut self, about: &[Subject]) -> Answer<()> {
        about.iter().try_for_each(|about| self.changed(about))
    }
    /// The document, and its state apart when it is large.
    fn live_read(&mut self, _about: &Resource) -> Answer<(LiveDocument, Option<Blob>)> {
        not_offered()
    }
    fn live_seed(&mut self, _about: &Resource, _blob: &str) -> Answer<bool> {
        not_offered()
    }
    fn live_revert(&mut self, _about: &Resource) -> Answer<bool> {
        not_offered()
    }
    fn live_guard(
        &mut self,
        _about: &Resource,
        _read: &[Vec<Right>],
        _write: &[Vec<Right>],
    ) -> Answer<()> {
        not_offered()
    }
    fn live_clear(&mut self, _about: &Resource) -> Answer<()> {
        not_offered()
    }
    fn send(&mut self, _request: Request) -> Answer<Reply> {
        not_offered()
    }
    fn secret_set(&mut self, _name: &str, _value: &str, _server: &str) -> Answer<()> {
        not_offered()
    }
    fn secret_set_mine(&mut self, _name: &str, _value: &str, _server: &str) -> Answer<()> {
        not_offered()
    }
    fn secret_is_set(&mut self, _name: &str) -> Answer<bool> {
        not_offered()
    }
    fn secret_remove(&mut self, _name: &str) -> Answer<()> {
        not_offered()
    }
    fn secret_sign(&mut self, _name: &str, _claims: &str) -> Answer<String> {
        not_offered()
    }
    fn secret_sign_bytes(&mut self, _name: &str, _content: &[u8]) -> Answer<Vec<u8>> {
        not_offered()
    }
    fn secret_public_key(&mut self, _name: &str) -> Answer<String> {
        not_offered()
    }
    fn servers(&mut self, _name: &str) -> Answer<Vec<(String, u16)>> {
        not_offered()
    }
    fn hook_open(&mut self, _name: &str, _about: &str) -> Answer<(String, String)> {
        not_offered()
    }
    fn hook_set_secret(&mut self, _name: &str, _about: &str, _secret: &str) -> Answer<()> {
        not_offered()
    }
    fn hook_close(&mut self, _name: &str, _about: &str) -> Answer<()> {
        not_offered()
    }
    fn find(&mut self, _text: &str, _limit: u32) -> Answer<Vec<Party>> {
        not_offered()
    }
    fn party_lookup(&mut self, _parties: &[Grantee]) -> Answer<Vec<Party>> {
        not_offered()
    }
    fn accounts(&mut self, _people: &[String]) -> Answer<Vec<Option<String>>> {
        not_offered()
    }
    fn positions(&mut self, _people: &[String]) -> Answer<Vec<Option<Position>>> {
        not_offered()
    }
    fn changeable(&mut self, _people: &[String]) -> Answer<Vec<Option<Changeable>>> {
        not_offered()
    }
    fn set_position(
        &mut self,
        _person: &str,
        _title: Option<&str>,
        _department: Option<&str>,
    ) -> Answer<()> {
        not_offered()
    }
    fn time_zones(&mut self, _people: &[String]) -> Answer<Vec<Option<String>>> {
        not_offered()
    }
    fn standing_of(&mut self, _people: &[String]) -> Answer<Vec<Standing>> {
        not_offered()
    }
    fn given_to(&mut self, _event: &str) -> Answer<GivenTo> {
        not_offered()
    }
    fn things_left(
        &mut self,
        _event: &str,
        _after: Option<&str>,
        _limit: u32,
    ) -> Answer<(Vec<Thing>, Option<String>)> {
        not_offered()
    }
    fn hand_over(&mut self, _event: &str, _thing: (&str, &str), _person: &str) -> Answer<()> {
        not_offered()
    }
    fn let_go(&mut self, _event: &str, _thing: (&str, &str)) -> Answer<()> {
        not_offered()
    }
    fn leave(
        &mut self,
        _event: &str,
        _thing: (&str, &str),
        _name: &str,
        _size: Option<u64>,
    ) -> Answer<()> {
        not_offered()
    }
    fn leave_later(&mut self, _thing: (&str, &str), _name: &str, _size: Option<u64>) -> Answer<()> {
        not_offered()
    }
    fn new_owner(&mut self, _event: &str) -> Answer<Option<String>> {
        not_offered()
    }
    fn settled(&mut self, _event: &str) -> Answer<()> {
        not_offered()
    }
    fn by_address(&mut self, _addresses: &[String]) -> Answer<Vec<Option<Party>>> {
        not_offered()
    }
    fn members(&mut self, _group: &str, _after: Option<&str>, _limit: u32) -> Answer<Vec<Party>> {
        not_offered()
    }
    fn render(
        &mut self,
        _name: &str,
        _content: &str,
        _images: &[String],
        _format: Format,
    ) -> Answer<Blob> {
        not_offered()
    }
}

fn service<T: Serialize>(
    arguments: impl Serialize,
    run: impl FnOnce(&mut dyn Services) -> Answer<T>,
) -> Answer<T> {
    with(arguments, |host| match host.services() {
        Some(services) => run(services),
        None => not_offered(),
    })
}

macro_rules! forward {
    ($($name:ident($($argument:ident: $type:ty),*) -> $answer:ty;)*) => {$(
        pub(crate) fn $name($($argument: $type),*) -> Answer<$answer> {
            service(($($argument,)*), |services| services.$name($($argument),*))
        }
    )*};
}

forward! {
    blob_get(id: &str) -> Blob;
    blob_read(id: &str, offset: u64, length: u32) -> Vec<u8>;
    blob_keep(id: &str) -> ();
    blob_release(id: &str) -> ();
    package_get(path: &str) -> File;
    package_list(after: Option<&str>, limit: u32) -> Vec<File>;
    package_read(path: &str, edition: &str, offset: u64, length: u32) -> Vec<u8>;
    file_get(id: &str) -> Entry;
    file_children(folder: Option<&str>, after: Option<&str>, limit: u32) -> Listing;
    file_open(id: &str) -> Blob;
    file_reading(person: Option<&str>) -> Reading;
    file_readers(after: Option<&str>, limit: u32) -> Readers;
    file_mine(person: Option<&str>, part: Part<'_>) -> Listing;
    file_open_for(person: &str, id: &str) -> Blob;
    file_picture(person: Option<&str>, id: &str) -> Vec<u8>;
    file_still(person: Option<&str>, ids: &[String]) -> Vec<String>;
    file_create(folder: &str, name: &str, blob: &str) -> Entry;
    file_granted(after: Option<&str>, limit: u32) -> Grants;
    file_replace(id: &str, blob: &str, version: &str, keep: Keep) -> Entry;
    file_replace_end(id: &str, content: (u64, &str), terms: (&str, Keep)) -> Entry;
    file_set_preview(id: &str, picture: &str, version: &str) -> ();
    publish(name: &str, about: &Subject) -> ();
    enqueue(name: &str, input: &str, run_at: Option<Timestamp>, key: Option<&str>) -> ();
    cancel(name: &str, key: &str) -> bool;
    notify(to: &[String], notification: &Notification) -> u32;
    withdraw(about: &Subject) -> ();
    search_put(entries: &[SearchEntry]) -> ();
    search_find(query: &str, about: Option<&Subject>, limit: u32) -> Vec<Hit>;
    search_newest(query: &str, about: Option<&Subject>, after: Option<&str>, limit: u32) -> Found;
    search_sift(query: &str, ids: &[String]) -> Sifted;
    search_remove(ids: &[String]) -> ();
    changed(about: &Subject) -> ();
    tell(name: &str, text: &str) -> ();
    changed_all(about: &[Subject]) -> ();
    live_read(about: &Resource) -> (LiveDocument, Option<Blob>);
    secret_set(name: &str, value: &str, server: &str) -> ();
    secret_set_mine(name: &str, value: &str, server: &str) -> ();
    secret_is_set(name: &str) -> bool;
    secret_remove(name: &str) -> ();
    secret_sign(name: &str, claims: &str) -> String;
    secret_sign_bytes(name: &str, content: &[u8]) -> Vec<u8>;
    secret_public_key(name: &str) -> String;
    servers(name: &str) -> Vec<(String, u16)>;
    hook_open(name: &str, about: &str) -> (String, String);
    hook_set_secret(name: &str, about: &str, secret: &str) -> ();
    hook_close(name: &str, about: &str) -> ();
    find(text: &str, limit: u32) -> Vec<Party>;
    party_lookup(parties: &[Grantee]) -> Vec<Party>;
    accounts(people: &[String]) -> Vec<Option<String>>;
    positions(people: &[String]) -> Vec<Option<Position>>;
    changeable(people: &[String]) -> Vec<Option<Changeable>>;
    time_zones(people: &[String]) -> Vec<Option<String>>;
    standing_of(people: &[String]) -> Vec<Standing>;
    given_to(event: &str) -> GivenTo;
    new_owner(event: &str) -> Option<String>;
    things_left(event: &str, after: Option<&str>, limit: u32) -> (Vec<Thing>, Option<String>);
    by_address(addresses: &[String]) -> Vec<Option<Party>>;
    members(group: &str, after: Option<&str>, limit: u32) -> Vec<Party>;
}

pub(crate) type UploadHandle = u64;

pub(crate) fn set_position(
    person: &str,
    title: Option<&str>,
    department: Option<&str>,
) -> Answer<()> {
    refuse_reading()?;
    service((person, title, department), |services| {
        services.set_position(person, title, department)
    })
}

pub(crate) fn file_changes(
    person: Option<&str>,
    cursor: Option<&str>,
    limit: u32,
) -> Answer<Changes> {
    refuse_reading()?;
    service((person, cursor, limit), |services| {
        services.file_changes(person, cursor, limit)
    })
}

pub(crate) fn hand_over(event: &str, thing: (&str, &str), person: &str) -> Answer<()> {
    refuse_reading()?;
    service((event, thing, person), |services| {
        services.hand_over(event, thing, person)
    })
}

pub(crate) fn let_go(event: &str, thing: (&str, &str)) -> Answer<()> {
    refuse_reading()?;
    service((event, thing), |services| services.let_go(event, thing))
}

pub(crate) fn leave(event: &str, thing: (&str, &str), name: &str, size: Option<u64>) -> Answer<()> {
    refuse_reading()?;
    service((event, thing, name, size), |services| {
        services.leave(event, thing, name, size)
    })
}

pub(crate) fn leave_later(thing: (&str, &str), name: &str, size: Option<u64>) -> Answer<()> {
    refuse_reading()?;
    service((thing, name, size), |services| {
        services.leave_later(thing, name, size)
    })
}

pub(crate) fn settled(event: &str) -> Answer<()> {
    refuse_reading()?;
    service(event, |services| services.settled(event))
}

pub(crate) fn upload_start(name: &str, media_type: &str) -> Answer<UploadHandle> {
    refuse_reading()?;
    service((name, media_type), |services| {
        services.upload_start(name, media_type)
    })
}

pub(crate) fn upload_write(upload: &mut UploadHandle, chunk: &[u8]) -> Answer<()> {
    refuse_reading()?;
    let upload = *upload;
    service((chunk,), |services| services.upload_write(upload, chunk))
}

pub(crate) fn upload_finish(upload: UploadHandle) -> Answer<Blob> {
    refuse_reading()?;
    service((), |services| services.upload_finish(upload))
}

pub(crate) fn live_seed(about: &Resource, blob: &str) -> Answer<bool> {
    refuse_reading()?;
    service((about, blob), |services| services.live_seed(about, blob))
}

pub(crate) fn live_revert(about: &Resource) -> Answer<bool> {
    refuse_reading()?;
    service((about,), |services| services.live_revert(about))
}

pub(crate) fn live_clear(about: &Resource) -> Answer<()> {
    refuse_reading()?;
    service((about,), |services| services.live_clear(about))
}

pub(crate) fn send(request: Request) -> Answer<Reply> {
    if !matches!(request.method, Method::Get) {
        refuse_reading()?;
    }
    service((&request,), |services| services.send(request.clone()))
}

pub(crate) fn render(name: &str, content: &str, images: &[String], format: Format) -> Answer<Blob> {
    refuse_reading()?;
    service((name, content, images, format), |services| {
        services.render(name, content, images, format)
    })
}

pub(crate) fn live_guard(
    about: &Resource,
    read: &[Vec<Right>],
    write: &[Vec<Right>],
) -> Answer<()> {
    refuse_reading()?;
    service((about, read, write), |services| {
        services.live_guard(about, read, write)
    })
}
