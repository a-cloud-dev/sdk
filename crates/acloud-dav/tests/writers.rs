#[path = "notes/plugin.rs"]
mod plugin;

mod common;

use std::thread;
use std::time::Duration;

use acloud::db::statement;
use acloud::http::Response;
use acloud::prelude::Error;
use acloud::testing::TestApp;

use common::{HOME, app, ask, text, write};

/// Sends both requests while another writer holds `lock`, so that each has
/// read the note before either can change it.
fn at_once(
    app: &mut TestApp,
    lock: &'static str,
    method: &'static str,
    headers: &[(&'static str, String)],
    bodies: [&'static str; 2],
) -> Vec<u16> {
    let writers = bodies.map(|body| {
        let (session, headers) = (app.session(), headers.to_vec());
        move || {
            let mut other = session.open().unwrap_or_else(|error| panic!("{error}"));
            let headers: Vec<(&str, &str)> = headers
                .iter()
                .map(|(name, value)| (*name, value.as_str()))
                .collect();
            let path = format!("{HOME}shared.txt");
            let answer: Response = ask(&mut other, method, &path, &headers, body);
            answer.status
        }
    });
    let mut started = None;
    let is_taken_back = lock == HOLD_NAME;
    let held = app.run(|| {
        statement(lock).execute()?;
        started = Some(writers.map(thread::spawn));
        thread::sleep(Duration::from_millis(1500));
        if is_taken_back {
            return Err(Error::internal("taken back"));
        }
        Ok(())
    });
    assert_eq!(held.is_err(), is_taken_back, "{held:?}");
    let started = started.unwrap_or_else(|| panic!("the writers never started"));
    let mut statuses: Vec<u16> = started
        .into_iter()
        .map(|writer| writer.join().unwrap_or_else(|_| panic!("a writer failed")))
        .collect();
    statuses.sort_unstable();
    statuses
}

const HOLD_ROWS: &str = r#"UPDATE "note" SET "text" = "text""#;
/// A note of the same name that is written and then taken back.
const HOLD_NAME: &str = r#"INSERT INTO "note" ("person", "name", "etag", "text")
    VALUES ('1', 'shared.txt', 'held', 'held')"#;

#[test]
fn of_two_programs_replacing_one_note_exactly_one_is_told_it_changed() {
    let mut app = app();
    let etag = write(&mut app, "shared.txt", "first");

    let statuses = at_once(
        &mut app,
        HOLD_ROWS,
        "PUT",
        &[("if-match", etag)],
        ["of the phone", "of the laptop"],
    );

    assert_eq!(statuses, [204, 412]);
}

#[test]
fn of_two_programs_deleting_one_note_exactly_one_is_told_it_changed() {
    let mut app = app();
    let etag = write(&mut app, "shared.txt", "first");

    let statuses = at_once(
        &mut app,
        HOLD_ROWS,
        "DELETE",
        &[("if-match", etag)],
        ["", ""],
    );

    assert_eq!(statuses, [204, 412]);
}

#[test]
fn of_two_programs_creating_one_note_exactly_one_succeeds() {
    let mut app = app();

    let statuses = at_once(
        &mut app,
        HOLD_NAME,
        "PUT",
        &[("if-none-match", "*".to_owned())],
        ["of the phone", "of the laptop"],
    );

    assert_eq!(statuses, [201, 412]);
}

#[test]
fn what_is_no_text_is_refused_and_not_changed_silently() {
    let mut app = app();

    let answer = app.served(acloud::serve::Served {
        method: "PUT".to_owned(),
        path: format!("{HOME}picture.txt"),
        query: String::new(),
        headers: Vec::new(),
        body: vec![0xff, 0xfe, b'a'],
        upload: None,
    });
    let answer = answer.unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(answer.status, 400, "{}", text(&answer));
    let got = ask(&mut app, "GET", &format!("{HOME}picture.txt"), &[], "");
    assert_eq!(got.status, 404);
}

#[test]
fn a_name_is_never_the_folder_above() {
    let mut app = app();
    write(&mut app, "one.txt", "x");

    for path in ["..", "../2/one.txt", "./one.txt", "a\\b", "a\0b"] {
        let answer = ask(&mut app, "PUT", &format!("{HOME}{path}"), &[], "x");
        assert_eq!(answer.status, 404, "{path:?}");
    }
    let above = format!("{HOME}../2/one.txt");
    let headers = [("destination", above.as_str())];
    let answer = ask(&mut app, "MOVE", &format!("{HOME}one.txt"), &headers, "");
    assert_eq!(answer.status, 403);
}

#[test]
fn a_list_of_etags_is_a_condition_like_one_etag() {
    let mut app = app();
    let etag = write(&mut app, "one.txt", "x");
    let path = format!("{HOME}one.txt");

    for method in ["PUT", "DELETE"] {
        let headers = [("if-match", r#""old", "older""#)];
        let answer = ask(&mut app, method, &path, &headers, "y");
        assert_eq!(answer.status, 412, "{method}");
    }
    let listed = format!(r#""old", {etag}"#);
    let headers = [("if-match", listed.as_str())];
    assert_eq!(ask(&mut app, "PUT", &path, &headers, "y").status, 204);
}
