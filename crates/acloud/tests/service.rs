#![cfg(feature = "testing")]
//! The example of `guide/service.md`, word for word, in the local server.

use std::path::Path;

use acloud::prelude::*;
use acloud::testing::TestApp;

#[path = "notes/plugin.rs"]
mod plugin;
use plugin::Note;

const GUIDE: &str = include_str!("../../../guide/service.md");
const EXAMPLE: &str = include_str!("notes/plugin.rs");

fn app() -> Result<TestApp> {
    let mut app = TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/notes"))?;
    app.app_password("7", "ada", "s3cret");
    Ok(app)
}

fn kept(app: &mut TestApp) -> Result<Vec<(String, String)>> {
    let notes = app.run(|| Note::query().all())?;
    Ok(notes
        .into_iter()
        .map(|note| (note.owner, note.text))
        .collect())
}

#[test]
fn the_guide_shows_exactly_the_example_that_is_tested() {
    assert!(GUIDE.contains(EXAMPLE));
}

#[test]
fn a_person_signs_in_and_what_they_write_is_theirs() -> Result<()> {
    let mut app = app()?;
    let mut client = app.connect(7500)?;

    assert_eq!(client.line()?, "name and password");
    client.send("ada s3cret\r\n")?;
    assert_eq!(client.line()?, "welcome");
    client.send("buy mi")?;
    assert!(client.line().is_err());
    client.send("lk\ncall home\n")?;

    assert_eq!(
        (client.line()?, client.line()?),
        ("kept".into(), "kept".into())
    );
    let mine = |text: &str| ("7".to_owned(), text.to_owned());
    assert_eq!(kept(&mut app)?, [mine("buy milk"), mine("call home")]);
    client.leave()?;
    Ok(())
}

#[test]
fn a_wrong_password_ends_the_connection_and_keeps_nothing() -> Result<()> {
    let mut app = app()?;
    let mut client = app.connect(7500)?;

    client.send("ada wrong\nbuy milk\n")?;

    assert_eq!(client.received()?, b"name and password\nno\n");
    assert!(client.is_closed());
    assert!(kept(&mut app)?.is_empty());
    Ok(())
}

#[test]
fn many_connections_are_held_at_once() -> Result<()> {
    let mut app = app()?;
    let mut clients = Vec::new();
    for _ in 0..50 {
        clients.push(app.connect(7500)?);
    }

    for client in &mut clients {
        client.send("ada s3cret\n")?;
    }
    for (number, client) in clients.iter_mut().enumerate() {
        client.send(format!("note {number}\n"))?;
        assert!(client.received()?.ends_with(b"welcome\nkept\n"));
    }

    assert_eq!(kept(&mut app)?.len(), 50);
    Ok(())
}
