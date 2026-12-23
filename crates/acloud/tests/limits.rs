#![cfg(feature = "testing")]
//! What the server refuses for its size, a local test refuses too.

use std::path::Path;

use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::testing::TestApp;
use acloud::{db, directory, search};

#[acloud::resource("view")]
struct Page;

#[acloud::jobs]
mod work {
    use acloud::prelude::*;

    #[job]
    pub fn import(_text: String) -> Result<()> {
        Ok(())
    }
}

fn app() -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))
}

fn entry(id: usize, title: usize, text: usize) -> search::Entry {
    search::Entry {
        id: id.to_string(),
        about: vec![(&Page::item(1)).into()],
        title: "t".repeat(title),
        text: "x".repeat(text),
        path: "/".to_owned(),
        changed_at: Timestamp::now(),
    }
}

fn status<T>(outcome: Result<T>) -> Option<u16> {
    outcome.err().map(|error| error.kind().status())
}

#[test]
fn an_entry_of_the_search_has_the_size_of_the_server() -> Result<()> {
    let mut app = app()?;
    let mut put = |entry: search::Entry| status(app.run(|| search::put(&[entry])));

    assert_eq!(put(entry(1, 300, 64 * 1024)), None);
    assert_eq!(put(entry(1, 301, 0)), Some(429));
    assert_eq!(put(entry(1, 1, 64 * 1024 + 1)), Some(429));
    let mut nothing = entry(1, 1, 1);
    nothing.about.clear();
    assert_eq!(put(nothing), Some(422));
    let mut far = entry(1, 1, 1);
    far.path = "https://example.org/".to_owned();
    assert_eq!(put(far), Some(422));
    Ok(())
}

#[test]
fn one_transaction_holds_a_thousand_things_for_later() -> Result<()> {
    let mut app = app()?;
    let many = |count| (0..count).map(|id| entry(id, 1, 0)).collect::<Vec<_>>();

    let fits = app.run(|| search::put(&many(1000)));
    let too_many = app.run(|| search::put(&many(1001)));
    let too_large = app.run(|| {
        let large: Vec<_> = (0..17).map(|id| entry(id, 1, 64 * 1024)).collect();
        search::put(&large)
    });

    assert_eq!(status(fits), None);
    assert_eq!(status(too_many), Some(429));
    assert_eq!(status(too_large), Some(429));
    Ok(())
}

#[test]
fn what_an_undone_attempt_queued_leaves_room_again() -> Result<()> {
    let mut app = app()?;
    let many: Vec<_> = (0..600).map(|id| entry(id, 1, 0)).collect();

    let outcome = app.run(|| {
        let _ = db::attempt(|| -> Result<()> {
            search::put(&many)?;
            Err(Error::invalid("no"))
        });
        search::put(&many)
    });

    assert_eq!(status(outcome), None);
    Ok(())
}

#[test]
fn a_job_takes_a_short_input_and_a_short_key() -> Result<()> {
    let mut app = app()?;

    let large = app.run(|| work::IMPORT.enqueue(&"x".repeat(64 * 1024)));
    let long_key = app.run(|| work::IMPORT.key("k".repeat(201)).enqueue(&String::new()));

    assert_eq!(status(large), Some(429));
    assert_eq!(status(long_key), Some(422));
    Ok(())
}

#[test]
fn a_notification_names_few_things_and_few_people() -> Result<()> {
    let mut app = app()?;
    let told = || Notification::new("shared", &Page::item(1), "/");
    let people: Vec<String> = (0..501).map(|id| id.to_string()).collect();

    let crowd = app.run(|| told().send(&people));
    let things = app.run(|| {
        let many = (0..10).fold(told(), |told, id| told.about(&Page::item(id)));
        many.send(&people[..1])
    });
    let words = app.run(|| told().argument("a", "x".repeat(2048)).send(&people[..1]));

    assert_eq!(status(crowd), Some(429));
    assert_eq!(status(things), Some(422));
    assert_eq!(status(words), Some(429));
    Ok(())
}

#[test]
fn the_directory_is_searched_with_a_short_text() -> Result<()> {
    let mut app = app()?;

    let searched = app.run(|| directory::find(&"x".repeat(101), 10));

    assert_eq!(status(searched), Some(429));
    Ok(())
}
