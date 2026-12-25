#![cfg(feature = "testing")]
//! Two sessions meet in one database.

use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::time::Duration;

use acloud::directory;
use acloud::prelude::*;
use acloud::testing::TestApp;

#[derive(Table)]
pub struct Project {
    id: Id,
    name: String,
}

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app")
}

#[test]
fn a_second_session_waits_for_the_first_and_then_conflicts() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let session = app.session();
    let (inserted, waiting) = channel();

    let second = std::thread::spawn(move || -> Result<()> {
        let mut other = session.open()?;
        waiting.recv().map_err(Error::internal)?;
        other.run(|| Project::insert(NewProject { name: "one".into() }).map(drop))
    });
    app.run(|| {
        Project::insert(NewProject { name: "one".into() })?;
        inserted.send(()).map_err(Error::internal)?;
        std::thread::sleep(Duration::from_millis(300));
        Ok(())
    })?;
    let second = second.join().map_err(|_| Error::internal("panicked"))?;

    assert_eq!(second.err().map(|e| e.kind().status()), Some(409));
    assert_eq!(app.run(|| Project::query().count())?, 1);
    Ok(())
}

#[acloud::resource("view", "edit", "share")]
struct Board;

#[test]
fn another_person_in_a_second_session_sees_what_was_shared() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    app.stand_ins().add_person("2", "Robin");
    app.run(|| {
        Board::item(1).register()?;
        Board::item(1)
            .share(&Grantee::User("2".into()), &["view", "edit"])
            .map(drop)
    })?;
    let session = app.session();

    let theirs = std::thread::spawn(move || -> Result<(bool, usize)> {
        let mut other = session.open()?;
        other.sign_in("2", "Robin");
        let may = other.run(|| Board::item(1).can("edit"))?;
        let known = other.run(|| directory::find("Rob", 5))?;
        Ok((may, known.len()))
    });
    let theirs = theirs.join().map_err(|_| Error::internal("panicked"))?;

    assert_eq!(theirs?, (true, 1));
    Ok(())
}
