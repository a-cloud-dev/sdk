#![cfg(feature = "testing")]
//! The services as a plugin uses them, against the stand-ins of the test support.

use std::path::Path;
use std::time::Duration;

use acloud::events::platform;
use acloud::http::Method;
use acloud::pages::{Answer, invalid, redirect};
use acloud::prelude::*;
use acloud::serde_json::json;
use acloud::testing::TestApp;
use acloud::{Subject, blobs, directory, fetch, files, live, notifications, search, secrets};

#[acloud::resource("view", "share")]
#[derive(Table)]
pub struct Note {
    id: Id,
    title: String,
    done: bool,
}

/// A note was added.
#[event]
pub const NOTE_ADDED: Event<Note>;

#[event("A note was removed.")]
pub const NOTE_REMOVED: Event<Note>;

/// Stands for what `acloud-plugin add projects` writes.
mod projects {
    use acloud::events::{Elsewhere, Event};

    pub const ITEM_CHANGED: Event<Elsewhere> = Event::of_peer("projects", "item-changed", "item");
    pub const ITEM_GONE: Event<Elsewhere> = Event::of_peer("projects", "item-gone", "item");
}

#[data]
struct Import {
    url: String,
}

#[acloud::view]
struct Notes {
    notes: Vec<Note>,
    total: usize,
}

#[post("/notes/{title}")]
fn create(title: String) -> Result<()> {
    let note = Note::insert(NewNote {
        title: title.clone(),
        done: false,
    })?;
    NOTE_ADDED.publish(&note)?;
    live::changed(&note)?;
    let entry = search::Entry {
        id: note.id.to_string(),
        about: vec![(&note).into()],
        title: title.clone(),
        text: String::new(),
        path: "/".to_owned(),
        changed_at: Timestamp::now(),
    };
    search::put(&[entry])?;
    Note::item(note.id).register()?;
    Note::item(note.id).share(&Grantee::User("7".to_owned()), &["view"])?;
    notifications::Notification::new("added", &note, "/")
        .argument("title", title.clone())
        .send(&["7".to_owned(), "8".to_owned()])?;
    background::IMPORT
        .key("latest")
        .enqueue(&Import { url: title.clone() })?;
    if title == "fail" {
        return Err(Error::invalid("refused after telling everyone"));
    }
    Ok(())
}

#[post("/peek", read_only)]
fn peek() -> Result<()> {
    live::changed(acloud::Subject::new("note", 1))
}

#[acloud::jobs]
mod background {
    use acloud::prelude::*;

    use super::{Import, NewNote, Note};

    #[job]
    fn import(input: Import) -> Result<()> {
        if input.url == "broken" {
            return Err(Error::invalid("cannot be read"));
        }
        acloud::log::info!("attempt {}", acloud::jobs::attempt());
        Note::insert(NewNote {
            title: format!("imported {}", input.url),
            done: false,
        })
        .map(|_| ())
    }

    #[job]
    fn cleanup() -> Result<()> {
        acloud::log::info!("cleaned");
        Ok(())
    }

    #[job]
    fn remind() -> Result<()> {
        let zones = acloud::directory::time_zones(&["7", "8", "9"])?;
        acloud::log::info!("{zones:?}");
        Ok(())
    }
}

#[acloud::events]
mod listening {
    use acloud::events::platform;
    use acloud::prelude::*;

    use super::{NewNote, Note, projects};

    fn note(title: String) -> Result<()> {
        Note::insert(NewNote { title, done: false }).map(|_| ())
    }

    #[on(projects::ITEM_CHANGED)]
    fn item_changed(about: Id) -> Result<()> {
        note(format!("item {about}"))
    }

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(person: String) -> Result<()> {
        note(format!("without {person}"))
    }

    #[on(platform::GROUP_REMOVED)]
    fn group_removed(delivery: Delivery) -> Result<()> {
        note(format!("{} {}", delivery.source, delivery.subject.kind))
    }

    #[on(platform::GROUP_CHANGED)]
    fn group_changed(group: String) -> Result<()> {
        let people = acloud::directory::members(&group, None, 200)?;
        let names: Vec<String> = people.into_iter().map(|person| person.name).collect();
        note(names.join(" and "))
    }
}

#[acloud::search_source]
fn everything(after: Option<String>, limit: u32) -> Result<search::Batch> {
    let from: i64 = after.and_then(|id| id.parse().ok()).unwrap_or(0);
    let notes = Note::query()
        .filter(Note::ID.gt(from))
        .order_by(Note::ID)
        .page(Page { offset: 0, limit })
        .all()?;
    Ok(search::Batch {
        next: notes.last().map(|note| note.id.to_string()),
        entries: notes
            .into_iter()
            .map(|note| search::Entry {
                id: note.id.to_string(),
                about: vec![(&note).into()],
                title: note.title,
                text: String::new(),
                path: "/".to_owned(),
                changed_at: Timestamp::now(),
            })
            .collect(),
    })
}

#[acloud::pages]
mod screens {
    use acloud::pages::{Answer, invalid, redirect, show};
    use acloud::prelude::*;

    use super::{NewNote, Note, Notes};

    #[get("/", read_only)]
    fn list() -> Result<Answer> {
        let notes = Note::query().order_by("title").all()?;
        show(&Notes {
            total: notes.len(),
            notes,
        })
    }

    #[get("/notes/{id}", read_only)]
    fn one(id: Id) -> Result<Answer> {
        let note = Note::get(id)?;
        show(&Notes {
            notes: vec![note],
            total: 1,
        })
    }

    #[post("/notes")]
    fn add(input: Json<NewNote>) -> Result<Answer> {
        let note = Note::insert(input)?;
        if note.title.is_empty() {
            return Ok(invalid("title", "a note needs a title"));
        }
        Ok(redirect("/"))
    }
}

fn app() -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))
}

fn count(app: &mut TestApp) -> Result<i64> {
    app.run(|| Note::query().count())
}

#[test]
fn what_a_request_tells_others_happens_only_if_it_is_saved() -> Result<()> {
    let mut app = app()?;

    assert_eq!(app.post("/notes/fail", &()).status, 422);
    assert!(app.stand_ins().events.is_empty());
    assert!(app.stand_ins().jobs.is_empty());

    assert_eq!(app.post("/notes/milk", &()).status, 204, "{:?}", app.log());
    let held = app.stand_ins();
    assert_eq!(held.events[0].0, NOTE_ADDED.name());
    assert_eq!(held.events[0].1.kind, "note");
    assert_eq!(held.changes.len(), 1);
    assert_eq!(held.search.len(), 1);
    assert_eq!(held.notifications[0].0, ["7"]);
    assert_eq!(held.notifications[0].1.arguments[0].1, "milk");
    assert_eq!(held.jobs[0].key.as_deref(), Some("latest"));
    drop(held);
    assert_eq!(app.post("/peek", &()).status, 500);
    Ok(())
}

fn indexed(about: Subject) -> Result<()> {
    search::put(&[search::Entry {
        id: "entry".to_owned(),
        about: vec![about],
        title: "Planning".to_owned(),
        text: String::new(),
        path: "/".to_owned(),
        changed_at: Timestamp::now(),
    }])
}

#[test]
fn an_entry_is_found_by_whoever_can_read_what_it_is_about() -> Result<()> {
    let mut app = app()?;
    let friend = Grantee::User("7".to_owned());
    let own = |app: &mut TestApp| app.stand_ins().finds("1", "entry");
    let theirs = |app: &mut TestApp| app.stand_ins().finds("7", "entry");

    app.run(|| {
        Note::item(1).register()?;
        indexed(Subject::new("note", 1))
    })?;
    assert!(own(&mut app) && !theirs(&mut app));
    let share = app.run(|| Note::item(1).share(&friend, &["view"]))?;
    assert!(theirs(&mut app));
    app.run(|| acloud::sharing::revoke(share.id))?;
    assert!(!theirs(&mut app));
    let unseen = app.run(|| indexed(Subject::new("wish", 1)));
    assert!(format!("{unseen:?}").contains("nobody can see `wish`: declare the resource"));
    Ok(())
}

#[test]
fn a_job_gets_the_time_zones_of_people_who_were_given_something() -> Result<()> {
    let mut app = app()?;
    for (id, name) in [("7", "Rosa"), ("8", "Ben"), ("9", "Ida")] {
        app.stand_ins().add_person(id, name);
        app.stand_ins().set_time_zone(id, "Asia/Tokyo");
    }
    app.stand_ins().add_group("4", "Pilots", &["8"]);
    app.run(|| {
        Note::item(1).register()?;
        Note::item(1).share(&Grantee::User("7".to_owned()), &["view"])?;
        Note::item(1).share(&Grantee::Group("4".to_owned()), &["view"])
    })?;

    app.run_job("remind", "")?;

    let told = r#"[Some("Asia/Tokyo"), Some("Asia/Tokyo"), None]"#;
    assert!(app.log().join("\n").contains(told), "{:?}", app.log());
    Ok(())
}

#[test]
fn a_queued_job_runs_and_a_failed_one_stays() -> Result<()> {
    let mut app = app()?;
    app.post("/notes/a", &());
    app.post("/notes/b", &());

    assert_eq!(app.run_jobs()?, 1);
    assert_eq!(count(&mut app)?, 3);
    assert!(app.log().join("\n").contains("attempt 1"));
    app.run(|| {
        background::IMPORT.enqueue(&Import {
            url: "broken".into(),
        })
    })?;
    assert!(app.run_jobs().is_err());
    assert_eq!(app.stand_ins().jobs.len(), 1);
    app.run_job("cleanup", "")?;
    assert!(app.log().join("\n").contains("cleaned"));
    Ok(())
}

#[test]
fn a_later_job_waits_and_can_be_cancelled() -> Result<()> {
    let mut app = app()?;
    let later = Timestamp::now().plus(Duration::from_secs(3600));

    app.run(|| {
        let input = Import { url: "x".into() };
        background::IMPORT.at(later).key("k").enqueue(&input)
    })?;

    assert_eq!(app.run_jobs()?, 0);
    assert!(app.run(|| background::IMPORT.cancel("k"))?);
    assert!(!app.run(|| background::IMPORT.cancel("k"))?);
    Ok(())
}

#[test]
fn a_changed_group_is_read_again_if_something_is_shared_with_it() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().add_person("7", "Pia Nord");
    app.stand_ins().add_person("8", "Tom Reed");
    app.stand_ins().add_group("4", "Pilots", &["7"]);
    app.stand_ins().add_group("5", "Crane drivers", &["7"]);
    app.run(|| {
        Note::item(1).register()?;
        Note::item(1).share(&Grantee::Group("4".to_owned()), &["view"])
    })?;

    app.stand_ins().set_members("4", &["7", "8"]);
    app.deliver(platform::GROUP_CHANGED, "4")?;
    let other = app.deliver(platform::GROUP_CHANGED, "5");

    let entries = app.search_entries(None, 10)?.entries;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].title, "Pia Nord and Tom Reed");
    assert!(other.is_err(), "nothing is shared with this group");
    Ok(())
}

#[test]
fn events_and_search_reach_their_functions() -> Result<()> {
    let mut app = app()?;

    app.deliver(projects::ITEM_CHANGED, 4)?;
    app.deliver(platform::PERSON_REMOVED, "u-7")?;
    app.deliver(platform::GROUP_REMOVED, "g-1")?;

    let titles: Vec<String> = app
        .search_entries(None, 10)?
        .entries
        .into_iter()
        .map(|entry| entry.title)
        .collect();
    assert_eq!(titles, ["item 4", "without u-7", "platform group"]);
    assert!(app.deliver(projects::ITEM_GONE, 4).is_err());
    assert!(app.deliver(projects::ITEM_CHANGED, "four").is_err());
    Ok(())
}

#[test]
fn a_person_is_named_by_their_id() {
    let named = acloud::Subject::person("7");

    assert_eq!((named.kind.as_str(), named.id.as_str()), ("person", "7"));
}

#[test]
fn a_function_learns_which_plugin_calls_it() -> Result<()> {
    let mut app = app()?;
    assert_eq!(app.run(acloud::caller)?, None);

    app.called_by("calendar");

    assert_eq!(app.run(acloud::caller)?, Some("calendar".to_owned()));
    Ok(())
}

#[test]
fn a_declared_event_knows_its_name_and_what_it_is_about() -> Result<()> {
    let mut app = app()?;

    app.run(|| NOTE_ADDED.publish("9".parse::<Id>()?))?;

    assert_eq!(NOTE_ADDED.name(), "note-added");
    assert_eq!(NOTE_ADDED.source(), "acloud");
    let held = app.stand_ins();
    assert_eq!(held.events[0].1, acloud::Subject::new("note", 9));
    Ok(())
}

#[test]
fn a_page_shows_a_view_redirects_or_names_the_field() -> Result<()> {
    let mut app = app()?;

    let refused = app.visit(
        Method::Post,
        "/notes",
        &json!({ "title": "", "done": false }),
    );
    assert_eq!(refused, invalid("title", "a note needs a title"));
    assert_eq!(count(&mut app)?, 0, "nothing is saved with field errors");
    let added = app.visit(
        Method::Post,
        "/notes",
        &json!({ "title": "Milk", "done": false }),
    );
    assert_eq!(added, redirect("/"));

    let shown = app.visit(Method::Get, "/", &());
    let Answer::Page(screen) = shown else {
        panic!("{shown:?}");
    };
    assert_eq!(screen.name, "Notes");
    let props = screen.props;
    assert!(props.contains("\"title\":\"Milk\""), "{props}");
    assert_eq!(app.visit(Method::Get, "/notes/999", &()), Answer::NotFound);
    assert_eq!(app.visit(Method::Get, "/nothing", &()), Answer::NotFound);
    let wrong = app.visit(Method::Post, "/notes", &json!({}));
    assert!(matches!(wrong, Answer::Invalid(_)), "{wrong:?}");
    Ok(())
}

#[test]
fn files_blobs_secrets_people_and_other_servers() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().add_person("3", "Grace Hopper");
    let folder = app.stand_ins().add_folder(None, "data");
    app.stand_ins().add_file(Some(&folder), "a.txt", b"hello");
    app.stand_ins().give_file("1", &folder, true);
    app.stand_ins()
        .answer("https://api.example.org/", 200, r#"{"n":1}"#);

    app.run(|| {
        let file = files::all(Some(&folder))?.remove(0);
        let content = files::open(&file.id)?;
        assert_eq!(content.bytes()?, b"hello");
        let copy = blobs::store("b.txt", "text/plain", &vec![7; 600_000])?;
        assert_eq!(copy.size, 600_000);
        assert_eq!(copy.bytes()?.len(), 600_000);
        copy.keep()?;
        let created = files::create(&folder, "b.txt", &copy)?;
        let replaced = files::replace(&created.id, &content, &created.version)?;
        assert!(files::replace(&created.id, &content, &created.version).is_err());
        assert_eq!(replaced.size, 5);
        assert_eq!(files::get(&created.id)?.name, "b.txt");

        secrets::set_for("key", "s3cret", "api.example.org")?;
        assert!(secrets::is_set("key")?);
        let reply = fetch::get("https://api.example.org/n")
            .bearer("key")
            .send()?;
        assert_eq!(reply.json::<acloud::serde_json::Value>()?["n"], 1);
        secrets::remove("key")?;

        let found = directory::find("grace", 5)?;
        assert_eq!(found[0].grantee(), Grantee::User("3".into()));
        assert!(files::get("nothing").is_err_and(|e| e.kind().status() == 404));
        Ok(())
    })?;

    assert_eq!(app.stand_ins().requests[0].url, "https://api.example.org/n");
    assert_eq!(
        app.stand_ins().blob("blob-3").map(|found| found.1),
        Some(true)
    );
    Ok(())
}
