use super::authorization::share_in;
use super::bindings::acloud::platform::{
    blobs as wit_blobs, directory as wit_directory, events as wit_events,
    farewells as wit_farewells, files as wit_files, identity as wit_identity, jobs as wit_jobs,
    live as wit_live, notifications as wit_notifications, package_files as wit_package,
    profiles as wit_profiles, render as wit_render, search as wit_search, secrets as wit_secrets,
    servers as wit_servers, types, webhooks as wit_webhooks,
};
use super::{Answer, Fault, FaultKind};
use crate::blobs::Blob;
use crate::directory::{Party, PartyKind, Position};
use crate::farewell::{GivenTo, Thing};
use crate::files::{
    Changes, Entry, EntryKind, FolderGrant, Grants, Keep, Listing, Part, Reader, Readers, Reading,
    ReadingState,
};
use crate::identity::Standing;
use crate::notifications::Notification;
use crate::package::File;
use crate::profiles::Changeable;
use crate::render::Format;
use crate::search::{Entry as SearchEntry, Found, Hit, Sifted};
use crate::sharing::{Grantee, LiveDocument, Resource, Right};
use crate::{Subject, Timestamp};

pub(crate) type UploadHandle = wit_blobs::Upload;

fn subject(about: &Subject) -> types::Subject {
    types::Subject {
        kind: about.kind.clone(),
        id: about.id.clone(),
    }
}

pub(super) fn blob(found: types::Blob) -> Blob {
    Blob {
        id: found.id,
        name: found.name,
        media_type: found.media_type,
        size: found.size,
    }
}

pub(crate) fn upload_start(name: &str, media_type: &str) -> Answer<UploadHandle> {
    Ok(wit_blobs::Upload::create(name, media_type)?)
}

pub(crate) fn upload_write(upload: &mut UploadHandle, chunk: &[u8]) -> Answer<()> {
    Ok(upload.write(chunk)?)
}

pub(crate) fn upload_finish(upload: UploadHandle) -> Answer<Blob> {
    Ok(blob(wit_blobs::Upload::finish(upload)?))
}

pub(crate) fn render(name: &str, content: &str, images: &[String], format: Format) -> Answer<Blob> {
    let format = match format {
        Format::Pdf => wit_render::Format::Pdf,
        Format::Docx => wit_render::Format::Docx,
    };
    Ok(blob(wit_render::document(name, content, images, format)?))
}

pub(crate) fn blob_get(id: &str) -> Answer<Blob> {
    Ok(blob(wit_blobs::get(id)?))
}

pub(crate) fn blob_read(id: &str, offset: u64, length: u32) -> Answer<Vec<u8>> {
    Ok(wit_blobs::read(id, offset, length)?)
}

pub(crate) fn blob_keep(id: &str) -> Answer<()> {
    Ok(wit_blobs::keep(id)?)
}

pub(crate) fn blob_release(id: &str) -> Answer<()> {
    Ok(wit_blobs::release(id)?)
}

fn package_file(found: wit_package::File) -> File {
    File {
        path: found.path,
        size: found.size,
        edition: found.edition,
    }
}

pub(crate) fn package_get(path: &str) -> Answer<File> {
    Ok(package_file(wit_package::get(path)?))
}

pub(crate) fn package_list(after: Option<&str>, limit: u32) -> Answer<Vec<File>> {
    let found = wit_package::list(after, limit)?;
    Ok(found.into_iter().map(package_file).collect())
}

pub(crate) fn package_read(path: &str, edition: &str, offset: u64, length: u32) -> Answer<Vec<u8>> {
    Ok(wit_package::read(path, edition, offset, length)?)
}

fn entry(found: wit_files::Entry) -> Entry {
    Entry {
        id: found.id,
        kind: match found.kind {
            wit_files::EntryKind::File => EntryKind::File,
            wit_files::EntryKind::Folder => EntryKind::Folder,
        },
        name: found.name,
        media_type: found.media_type,
        size: found.size,
        version: found.version,
        changed_at: Timestamp::from_unix_micros(found.changed_at),
        writable: found.writable,
    }
}

pub(crate) fn file_get(id: &str) -> Answer<Entry> {
    Ok(entry(wit_files::get(id)?))
}

pub(crate) fn file_children(
    folder: Option<&str>,
    after: Option<&str>,
    limit: u32,
) -> Answer<Listing> {
    let found = wit_files::children(folder, after, limit)?;
    Ok(Listing {
        entries: found.entries.into_iter().map(entry).collect(),
        next: found.next,
    })
}

pub(crate) fn file_granted(after: Option<&str>, limit: u32) -> Answer<Grants> {
    let found = wit_files::granted(after, limit)?;
    let grant = |found: wit_files::FolderGrant| FolderGrant {
        folder: entry(found.folder),
        person: found.person,
        since: Timestamp::from_unix_micros(found.since),
    };
    Ok(Grants {
        grants: found.grants.into_iter().map(grant).collect(),
        next: found.next,
    })
}

fn moment(micros: i64) -> Timestamp {
    Timestamp::from_unix_micros(micros)
}

pub(crate) fn file_reading(person: Option<&str>) -> Answer<Reading> {
    let found = wit_files::reading(person)?;
    Ok(Reading {
        state: match found.state {
            wit_files::ReadingState::NotAsked => ReadingState::NotAsked,
            wit_files::ReadingState::Refused => ReadingState::Refused,
            wit_files::ReadingState::Given => ReadingState::Given,
            wit_files::ReadingState::SwitchedOff => ReadingState::SwitchedOff,
        },
        kinds: found.kinds,
        with_shared: found.with_shared,
        since: found.since.map(moment),
    })
}

pub(crate) fn file_readers(after: Option<&str>, limit: u32) -> Answer<Readers> {
    let found = wit_files::readers(after, limit)?;
    let reader = |one: wit_files::Reader| Reader {
        person: one.person,
        kinds: one.kinds,
        with_shared: one.with_shared,
        since: moment(one.since),
    };
    Ok(Readers {
        readers: found.readers.into_iter().map(reader).collect(),
        next: found.next,
    })
}

pub(crate) fn file_mine(person: Option<&str>, part: Part<'_>) -> Answer<Listing> {
    let found = wit_files::mine(person, part.kind, part.after, part.limit, part.newest_first)?;
    Ok(Listing {
        entries: found.entries.into_iter().map(entry).collect(),
        next: found.next,
    })
}

pub(crate) fn file_open_for(person: &str, id: &str) -> Answer<Blob> {
    Ok(blob(wit_files::open_for(person, id)?))
}

pub(crate) fn file_picture(person: Option<&str>, id: &str) -> Answer<Vec<u8>> {
    Ok(wit_files::picture(person, id)?)
}

pub(crate) fn file_still(person: Option<&str>, ids: &[String]) -> Answer<Vec<String>> {
    Ok(wit_files::still(person, ids)?)
}

pub(crate) fn file_changes(
    person: Option<&str>,
    cursor: Option<&str>,
    limit: u32,
) -> Answer<Changes> {
    let found = wit_files::changes(person, cursor, limit)?;
    Ok(Changes {
        changed: found.changed.into_iter().map(entry).collect(),
        gone: found.gone,
        cursor: found.cursor,
        more: found.more,
        anew: found.anew,
    })
}

pub(crate) fn file_open(id: &str) -> Answer<Blob> {
    Ok(blob(wit_files::open(id)?))
}

pub(crate) fn file_create(folder: &str, name: &str, content: &str) -> Answer<Entry> {
    Ok(entry(wit_files::create(folder, name, content)?))
}

pub(crate) fn file_replace(id: &str, content: &str, version: &str, keep: Keep) -> Answer<Entry> {
    Ok(entry(wit_files::replace(id, content, version, kept(keep))?))
}

pub(crate) fn file_replace_end(
    id: &str,
    (start, end): (u64, &str),
    (version, keep): (&str, Keep),
) -> Answer<Entry> {
    let saved = wit_files::replace_end(id, start, end, version, kept(keep))?;
    Ok(entry(saved))
}

const fn kept(keep: Keep) -> wit_files::Keep {
    match keep {
        Keep::Version => wit_files::Keep::Version,
        Keep::Running => wit_files::Keep::Running,
    }
}

pub(crate) fn file_set_preview(id: &str, picture: &str, version: &str) -> Answer<()> {
    Ok(wit_files::set_preview(id, picture, version)?)
}

fn hit(found: wit_search::Hit) -> Hit {
    let about = found.about.into_iter().map(|one| Subject {
        kind: one.kind,
        id: one.id,
    });
    Hit {
        id: found.id,
        about: about.collect(),
        title: found.title,
        snippet: found.snippet,
        path: found.path,
        changed_at: Timestamp::from_unix_micros(found.changed_at),
    }
}

pub(crate) fn search_newest(
    query: &str,
    about: Option<&Subject>,
    after: Option<&str>,
    limit: u32,
) -> Answer<Found> {
    let about = about.map(subject);
    let page = wit_search::newest(query, about.as_ref(), after, limit)?;
    Ok(Found {
        hits: page.hits.into_iter().map(hit).collect(),
        next: page.next,
    })
}

pub(crate) fn search_sift(query: &str, ids: &[String]) -> Answer<Sifted> {
    let found = wit_search::sift(query, ids)?;
    Ok(Sifted {
        matching: found.matching,
        not_matching: found.not_matching,
    })
}

pub(crate) fn search_find(query: &str, about: Option<&Subject>, limit: u32) -> Answer<Vec<Hit>> {
    let about = about.map(subject);
    let found = wit_search::find(query, about.as_ref(), limit)?;
    Ok(found.into_iter().map(hit).collect())
}

pub(crate) fn publish(name: &str, about: &Subject) -> Answer<()> {
    Ok(wit_events::publish(name, &subject(about))?)
}

pub(crate) fn enqueue(
    name: &str,
    input: &str,
    run_at: Option<Timestamp>,
    key: Option<&str>,
) -> Answer<()> {
    Ok(wit_jobs::enqueue(&wit_jobs::Job {
        name: name.to_owned(),
        input: input.to_owned(),
        run_at: run_at.map(Timestamp::unix_micros),
        key: key.map(str::to_owned),
    })?)
}

pub(crate) fn cancel(name: &str, key: &str) -> Answer<bool> {
    Ok(wit_jobs::cancel(name, key)?)
}

pub(crate) fn notify(recipients: &[String], found: &Notification) -> Answer<u32> {
    let notification = wit_notifications::Notification {
        kind: found.kind.clone(),
        about: found.about.iter().map(subject).collect(),
        path: found.path.clone(),
        arguments: found.arguments.clone(),
        key: found.key.clone(),
    };
    Ok(wit_notifications::send(recipients, &notification)?)
}

pub(crate) fn withdraw(about: &Subject) -> Answer<()> {
    Ok(wit_notifications::withdraw(&subject(about))?)
}

pub(crate) fn search_put(entries: &[SearchEntry]) -> Answer<()> {
    let entries: Vec<wit_search::Entry> = entries
        .iter()
        .map(|found| wit_search::Entry {
            id: found.id.clone(),
            about: found.about.iter().map(subject).collect(),
            title: found.title.clone(),
            text: found.text.clone(),
            path: found.path.clone(),
            changed_at: found.changed_at.unix_micros(),
        })
        .collect();
    Ok(wit_search::put(&entries)?)
}

pub(crate) fn search_remove(ids: &[String]) -> Answer<()> {
    Ok(wit_search::remove(ids)?)
}

pub(crate) fn changed(about: &Subject) -> Answer<()> {
    Ok(wit_live::changed(&subject(about))?)
}

pub(crate) fn tell(name: &str, text: &str) -> Answer<()> {
    Ok(wit_live::tell(name, text)?)
}

pub(crate) fn changed_all(about: &[Subject]) -> Answer<()> {
    let about: Vec<_> = about.iter().map(subject).collect();
    Ok(wit_live::changed_all(&about)?)
}

fn room(about: &Resource) -> types::Subject {
    subject(&Subject::new(about.kind(), about.id()))
}

pub(crate) fn live_read(about: &Resource) -> Answer<(LiveDocument, Option<Blob>)> {
    let found = wit_live::read(&room(about))?;
    let document = LiveDocument {
        version: found.version,
        snapshot: found.snapshot,
        snapshot_version: found.snapshot_version,
        snapshot_by: found.snapshot_by,
    };
    Ok((document, found.large.map(blob)))
}

pub(crate) fn live_seed(about: &Resource, blob: &str) -> Answer<bool> {
    Ok(wit_live::seed(&room(about), blob)?)
}

pub(crate) fn live_revert(about: &Resource) -> Answer<bool> {
    Ok(wit_live::revert(&room(about))?)
}

fn groups(found: &[Vec<Right>]) -> Vec<Vec<wit_live::Right>> {
    let right = |one: &Right| wit_live::Right {
        about: subject(&Subject::new(&one.kind, &one.id)),
        action: one.action.clone(),
    };
    found
        .iter()
        .map(|one_of| one_of.iter().map(right).collect())
        .collect()
}

pub(crate) fn live_guard(
    about: &Resource,
    read: &[Vec<Right>],
    write: &[Vec<Right>],
) -> Answer<()> {
    Ok(wit_live::guard(
        &room(about),
        &groups(read),
        &groups(write),
    )?)
}

pub(crate) fn live_clear(about: &Resource) -> Answer<()> {
    Ok(wit_live::clear(&room(about))?)
}

pub(crate) fn secret_set(name: &str, value: &str, server: &str) -> Answer<()> {
    Ok(wit_secrets::set(name, value, server)?)
}

pub(crate) fn secret_set_mine(name: &str, value: &str, server: &str) -> Answer<()> {
    Ok(wit_secrets::set_mine(name, value, server)?)
}

pub(crate) fn secret_is_set(name: &str) -> Answer<bool> {
    Ok(wit_secrets::is_set(name)?)
}

pub(crate) fn secret_remove(name: &str) -> Answer<()> {
    Ok(wit_secrets::remove(name)?)
}

pub(crate) fn secret_sign(name: &str, claims: &str) -> Answer<String> {
    Ok(wit_secrets::sign_jwt(name, claims)?)
}

pub(crate) fn secret_sign_bytes(name: &str, content: &[u8]) -> Answer<Vec<u8>> {
    Ok(wit_secrets::sign(name, content)?)
}

pub(crate) fn secret_public_key(name: &str) -> Answer<String> {
    Ok(wit_secrets::public_key(name)?)
}

pub(crate) fn servers(name: &str) -> Answer<Vec<(String, u16)>> {
    let found = wit_servers::list(name)?;
    Ok(found
        .into_iter()
        .map(|server| (server.host, server.port))
        .collect())
}

pub(crate) fn hook_open(name: &str, about: &str) -> Answer<(String, String)> {
    let hook = wit_webhooks::open(name, about)?;
    Ok((hook.url, hook.secret))
}

pub(crate) fn hook_set_secret(name: &str, about: &str, secret: &str) -> Answer<()> {
    Ok(wit_webhooks::set_secret(name, about, secret)?)
}

pub(crate) fn hook_close(name: &str, about: &str) -> Answer<()> {
    Ok(wit_webhooks::close(name, about)?)
}

fn party(found: wit_directory::Party) -> Party {
    Party {
        kind: match found.kind {
            wit_directory::PartyKind::User => PartyKind::User,
            wit_directory::PartyKind::Group => PartyKind::Group,
        },
        id: found.id,
        name: found.name,
    }
}

pub(crate) fn find(text: &str, limit: u32) -> Answer<Vec<Party>> {
    let found = wit_directory::find(text, limit)?;
    Ok(found.into_iter().map(party).collect())
}

pub(crate) fn party_lookup(parties: &[Grantee]) -> Answer<Vec<Party>> {
    let wanted: Vec<wit_directory::PartyRef> = parties
        .iter()
        .filter_map(|grantee| {
            let (kind, id) = match grantee {
                Grantee::User(id) => (wit_directory::PartyKind::User, id),
                Grantee::Group(id) => (wit_directory::PartyKind::Group, id),
                Grantee::Everyone => return None,
            };
            Some(wit_directory::PartyRef {
                kind,
                id: id.clone(),
            })
        })
        .collect();
    let found = wit_directory::lookup(&wanted)?;
    Ok(found.into_iter().map(party).collect())
}

pub(crate) fn accounts(people: &[String]) -> Answer<Vec<Option<String>>> {
    Ok(wit_directory::accounts(people)?)
}

pub(crate) fn standing_of(people: &[String]) -> Answer<Vec<Standing>> {
    let found = wit_identity::standing_of(people)?.into_iter();
    let standing = found.map(|one| match one {
        wit_identity::Standing::Active => Standing::Active,
        wit_identity::Standing::Away => Standing::Away,
        wit_identity::Standing::Gone => Standing::Gone,
        wit_identity::Standing::Unknown => Standing::Unknown,
    });
    Ok(standing.collect())
}

pub(crate) fn given_to(event: &str) -> Answer<GivenTo> {
    Ok(match wit_farewells::given_to(event)? {
        wit_farewells::Receiver::Person(id) => GivenTo::Person(id),
        wit_farewells::Receiver::TeamFolder(id) => GivenTo::TeamFolder(id),
        wit_farewells::Receiver::Nobody => GivenTo::Nobody,
    })
}

pub(crate) fn things_left(
    event: &str,
    after: Option<&str>,
    limit: u32,
) -> Answer<(Vec<Thing>, Option<String>)> {
    let page = wit_farewells::things(event, after, limit)?;
    let things = page.things.into_iter().map(|one| Thing {
        kind: one.kind,
        id: one.id,
        is_owned: one.is_owned,
        shares: one.shares.into_iter().map(share_in).collect(),
    });
    Ok((things.collect(), page.next))
}

pub(crate) fn hand_over(event: &str, thing: (&str, &str), person: &str) -> Answer<()> {
    Ok(wit_farewells::hand_over(event, thing.0, thing.1, person)?)
}

pub(crate) fn let_go(event: &str, thing: (&str, &str)) -> Answer<()> {
    Ok(wit_farewells::unregister(event, thing.0, thing.1)?)
}

fn left(name: &str, size: Option<u64>) -> wit_farewells::Left {
    wit_farewells::Left {
        name: name.to_owned(),
        size,
    }
}

pub(crate) fn leave(event: &str, thing: (&str, &str), name: &str, size: Option<u64>) -> Answer<()> {
    let left = left(name, size);
    Ok(wit_farewells::leave(event, thing.0, thing.1, &left)?)
}

pub(crate) fn leave_later(thing: (&str, &str), name: &str, size: Option<u64>) -> Answer<()> {
    let left = left(name, size);
    Ok(wit_farewells::leave_later(thing.0, thing.1, &left)?)
}

pub(crate) fn new_owner(event: &str) -> Answer<Option<String>> {
    Ok(wit_farewells::new_owner(event)?)
}

pub(crate) fn settled(event: &str) -> Answer<()> {
    Ok(wit_farewells::settled(event)?)
}

pub(crate) fn positions(people: &[String]) -> Answer<Vec<Option<Position>>> {
    let shown = |found: wit_directory::Position| Position {
        title: found.title,
        department: found.department,
    };
    let found = wit_directory::positions(people)?;
    Ok(found.into_iter().map(|one| one.map(shown)).collect())
}

pub(crate) fn changeable(people: &[String]) -> Answer<Vec<Option<Changeable>>> {
    let shown = |found: wit_profiles::AllowedChanges| Changeable {
        title: found.title,
        department: found.department,
    };
    let found = wit_profiles::allowed(people)?;
    Ok(found.into_iter().map(|one| one.map(shown)).collect())
}

pub(crate) fn set_position(
    person: &str,
    title: Option<&str>,
    department: Option<&str>,
) -> Answer<()> {
    let change = wit_profiles::PositionChange {
        title: title.map(str::to_owned),
        department: department.map(str::to_owned),
    };
    Ok(wit_profiles::set_position(person, &change)?)
}

pub(crate) fn time_zones(people: &[String]) -> Answer<Vec<Option<String>>> {
    Ok(wit_directory::time_zones(people)?)
}

pub(crate) fn by_address(addresses: &[String]) -> Answer<Vec<Option<Party>>> {
    let found = wit_directory::by_address(addresses)?;
    Ok(found.into_iter().map(|one| one.map(party)).collect())
}

pub(crate) fn members(group: &str, after: Option<&str>, limit: u32) -> Answer<Vec<Party>> {
    let found = wit_directory::members(group, after, limit)?;
    Ok(found.into_iter().map(party).collect())
}

impl From<types::Error> for Fault {
    fn from(error: types::Error) -> Self {
        use types::Error as E;
        let (kind, message) = match error {
            E::Denied => (FaultKind::Denied, String::new()),
            E::NotFound => (FaultKind::NotFound, String::new()),
            E::Invalid(message) => (FaultKind::Invalid, message),
            E::Conflict(message) => (FaultKind::Conflict, message),
            E::Limit(message) => (FaultKind::Limit, message),
            E::Unavailable => (FaultKind::Unavailable, String::new()),
        };
        Self { kind, message }
    }
}
