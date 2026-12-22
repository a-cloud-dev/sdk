#![cfg(all(feature = "testing", feature = "drafts"))]
//! Stand-in files have an owner and are shared, and two sessions meet in one
//! database.

use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::time::Duration;

use acloud::files;
use acloud::prelude::*;
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

#[derive(Table)]
pub struct Project {
    id: Id,
    name: String,
}

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app")
}

fn names() -> Result<Vec<String>> {
    let found = files::children(None, None, 100)?.entries;
    Ok(found.into_iter().map(|entry| entry.name).collect())
}

#[test]
fn a_file_is_seen_and_changed_as_far_as_it_is_shared() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let plans = app.stand_ins().add_folder(None, "plans");
    let inside = app.stand_ins().add_file(Some(&plans), "may.txt", b"may");
    let diary = app.stand_ins().add_file(None, "diary.txt", b"mine");
    app.stand_ins().add_person("2", "Robin");
    app.stand_ins().add_group("team", "Team", &["2"]);

    app.sign_in("2", "Robin");
    let before = app.run(names)?;
    let hidden = app.run(|| files::get(&diary));
    app.stand_ins()
        .share_file(&plans, Grantee::Group("team".into()), false);
    let shared = app.run(names)?;
    let read = app.run(|| files::get(&inside))?;
    let refused = app.run(|| {
        let content = files::open(&inside)?;
        files::create(Some(&plans), "june.txt", &content)
    });
    app.stand_ins()
        .share_file(&plans, Grantee::User("2".into()), true);
    let created = app.run(|| {
        let content = files::open(&inside)?;
        files::create(Some(&plans), "june.txt", &content)
    })?;
    app.sign_in("1", "Test user");
    let owners = app.run(|| files::get(&created.id))?;

    assert!(before.is_empty(), "{before:?}");
    assert_eq!(hidden.err().map(|e| e.kind().status()), Some(404));
    assert_eq!(shared, ["plans"]);
    assert!(!read.writable);
    assert_eq!(refused.err().map(|e| e.kind().status()), Some(403));
    assert!(created.writable && owners.writable);
    Ok(())
}

#[test]
fn another_owner_keeps_a_file_to_themselves() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let theirs = app.stand_ins().add_file(None, "theirs.txt", b"x");
    app.stand_ins().give_file(&theirs, "2");

    let found = app.run(|| files::open(&theirs));

    assert_eq!(found.err().map(|e| e.kind().status()), Some(404));
    Ok(())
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
