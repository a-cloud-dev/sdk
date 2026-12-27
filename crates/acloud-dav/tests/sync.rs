use std::path::Path;

use acloud::db::statement;
use acloud::http::Response;
use acloud::prelude::*;
use acloud::serve::Served;
use acloud::testing::TestApp;
use acloud_dav::{Answer, CALDAV, Changes, Dav, Entry, File, Name, Refusal, Tree, Value};

const BODY: Name = Name::new(CALDAV, "cal:calendar-data");
const MULTIGET: Name = Name::new(CALDAV, "cal:calendar-multiget");
const HOME: &str = "/remote.php/dav/notes/1/";

#[derive(Table)]
pub struct Note {
    pub id: Id,
    pub person: String,
    pub name: String,
    pub etag: String,
    pub text: String,
}

#[acloud::serve]
fn serve(request: Served) -> Result<Response> {
    let dav = Dav::new("/remote.php/dav/notes/")
        .namespace("cal", CALDAV)
        .props(&[(BODY, false)])
        .multiget(MULTIGET);
    Ok(dav.answer(request, &Notes))
}

struct Notes;

fn entry(note: &Note) -> Entry {
    Entry::file(&note.name, &note.etag, "text/plain", note.text.len() as u64).later(BODY)
}

fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn named(names: &[&str]) -> Result<Vec<Note>> {
    Note::query().filter(Note::NAME.is_in(owned(names))).all()
}

/// A note that says `big` stands for 16 KiB, more than one query could bring.
fn body(text: String) -> String {
    match text.as_str() {
        "big" => "a".repeat(16 * 1024),
        _ => text,
    }
}

impl Tree for Notes {
    fn folder(&self, path: &[&str]) -> Answer<Entry> {
        match path {
            [] => Ok(Entry::folder("Notes").synced("1")),
            _ => Err(Refusal::not_found()),
        }
    }

    fn children(&self, _path: &[&str]) -> Answer<Vec<Entry>> {
        Ok(Note::query().all()?.iter().map(entry).collect())
    }

    fn get(&self, _path: &[&str]) -> Answer<File> {
        Err(Refusal::not_found())
    }

    fn several(&self, _folder: &[&str], names: &[&str]) -> Answer<Vec<Entry>> {
        Ok(named(names)?.iter().map(entry).collect())
    }

    fn values(
        &self,
        _folder: &[&str],
        names: &[&str],
        _asked: &[Name],
    ) -> Answer<Vec<(String, Name, Value)>> {
        let found = named(names)?.into_iter();
        Ok(found
            .map(|note| (note.name, BODY, Value::Text(body(note.text))))
            .collect())
    }

    fn changes(
        &self,
        _folder: &[&str],
        since: Option<&str>,
        most: usize,
    ) -> Answer<Option<Changes>> {
        let from: i64 = match since {
            None => 0,
            Some(place) => match place.parse() {
                Ok(place) => place,
                Err(_) => return Ok(None),
            },
        };
        let notes = Note::query()
            .filter(Note::ID.gt(Id::from(from)))
            .order_by("id")
            .all()?;
        let more = notes.len() > most;
        let taken: Vec<&Note> = notes.iter().take(most).collect();
        let token = taken.last().map_or(from, |note| note.id.into());
        Ok(Some(Changes {
            changed: taken.into_iter().map(entry).collect(),
            gone: vec!["old.txt".to_owned()],
            token: token.to_string(),
            more,
        }))
    }
}

fn app_with(notes: u32) -> TestApp {
    let mut app = TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/notes"))
        .unwrap_or_else(|error| panic!("{error}"));
    app.run(|| {
        for n in 0..notes {
            statement(r#"INSERT INTO "note" ("person", "name", "etag", "text") VALUES ('1', $1, 'e', 'body')"#)
                .bind(format!("n{n}.txt"))
                .execute()?;
        }
        Ok(())
    })
    .unwrap_or_else(|error| panic!("{error}"));
    app
}

fn report(app: &mut TestApp, body: String) -> (u16, String) {
    let served = Served {
        method: "REPORT".to_owned(),
        path: HOME.to_owned(),
        query: String::new(),
        headers: Vec::new(),
        body: body.into_bytes(),
        upload: None,
    };
    let answer = app.served(served).unwrap_or_else(|error| panic!("{error}"));
    (
        answer.status,
        String::from_utf8_lossy(&answer.body).into_owned(),
    )
}

fn multiget(app: &mut TestApp, notes: u32) -> String {
    let hrefs: String = (0..notes)
        .map(|n| format!("<d:href>{HOME}n{n}.txt</d:href>"))
        .collect();
    let body = format!(
        r#"<c:calendar-multiget xmlns:c="{CALDAV}" xmlns:d="DAV:"><d:prop><d:getetag/><c:calendar-data/></d:prop>{hrefs}<d:href>{HOME}no.txt</d:href></c:calendar-multiget>"#
    );
    let (status, answer) = report(app, body);
    assert_eq!(status, 207, "{answer}");
    answer
}

fn sync(app: &mut TestApp, token: &str, limit: &str) -> (u16, String) {
    let body = format!(
        r#"<d:sync-collection xmlns:d="DAV:"><d:sync-token>{token}</d:sync-token>{limit}<d:prop><d:getetag/></d:prop></d:sync-collection>"#
    );
    report(app, body)
}

#[test]
fn a_thousand_named_notes_cost_two_queries_for_every_two_hundred() {
    let mut app = app_with(1000);

    let answer = multiget(&mut app, 1000);

    assert_eq!(
        answer
            .matches("<cal:calendar-data>body</cal:calendar-data>")
            .count(),
        1000
    );
    assert_eq!(answer.matches("404 Not Found").count(), 1);
    assert_eq!(app.platform_calls(), 12);
}

#[test]
fn a_synchronisation_tells_what_changed_and_what_is_gone() {
    let mut app = app_with(3);

    let (status, all) = sync(&mut app, "", "");

    assert_eq!(status, 207, "{all}");
    assert_eq!(all.matches("<d:getetag>").count(), 3);
    assert!(
        all.contains("<d:href>/remote.php/dav/notes/1/old.txt</d:href><d:status>HTTP/1.1 404"),
        "{all}"
    );
    assert!(
        all.contains("<d:sync-token>http://sabre.io/ns/sync/3</d:sync-token>"),
        "{all}"
    );
}

#[test]
fn a_synchronisation_stops_at_the_limit_of_the_program() {
    let mut app = app_with(5);
    let limit = "<d:limit><d:nresults>2</d:nresults></d:limit>";

    let (_, some) = sync(&mut app, "", limit);

    assert_eq!(some.matches("<d:getetag>").count(), 2);
    assert!(some.contains("507 Insufficient Storage"), "{some}");
    assert!(
        some.contains("<d:sync-token>http://sabre.io/ns/sync/2</d:sync-token>"),
        "{some}"
    );
}

#[test]
fn an_unknown_token_asks_the_program_to_start_over() {
    let mut app = app_with(1);

    let foreign = sync(&mut app, "urn:other", "");
    let garbled = sync(&mut app, "http://sabre.io/ns/sync/x", "");

    for (status, answer) in [foreign, garbled] {
        assert_eq!(status, 403);
        assert!(answer.contains("<d:valid-sync-token/>"), "{answer}");
    }
}

/// Notes of 16 KiB each, and the reply to naming them all.
fn answered(notes: u32) -> (usize, bool) {
    let mut app = app_with(notes);
    app.run(|| {
        statement(r#"UPDATE "note" SET "text" = 'big'"#).execute()?;
        Ok(())
    })
    .unwrap_or_else(|error| panic!("{error}"));
    let hrefs: String = (0..notes)
        .map(|n| format!("<d:href>{HOME}n{n}.txt</d:href>"))
        .collect();
    let body = format!(
        r#"<c:calendar-multiget xmlns:c="{CALDAV}" xmlns:d="DAV:"><d:prop><c:calendar-data/></d:prop>{hrefs}</c:calendar-multiget>"#
    );
    let served = Served {
        method: "REPORT".to_owned(),
        path: HOME.to_owned(),
        query: String::new(),
        headers: Vec::new(),
        body: body.into_bytes(),
        upload: None,
    };
    let answer = app.served(served).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(answer.status, 207);
    (answer.body.len(), answer.blob.is_some())
}

#[test]
fn an_answer_up_to_seven_mebibytes_is_sent_at_once() {
    let (length, is_blob) = answered(256);

    assert!(length > 3 * 1024 * 1024 && !is_blob, "{length} {is_blob}");
}

#[test]
fn a_larger_answer_goes_into_a_blob_the_app_need_not_know_of() {
    let (length, is_blob) = answered(512);

    assert!(length == 0 && is_blob, "{length} {is_blob}");
}
