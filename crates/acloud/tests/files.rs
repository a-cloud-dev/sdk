#![cfg(feature = "testing")]
//! A plugin sees the files a person gave it, with that person's rights.

use std::path::{Path, PathBuf};
use std::time::Duration;

use acloud::prelude::*;
use acloud::sharing::Grantee;
use acloud::testing::TestApp;
use acloud::{blobs, db, files};

#[derive(Table)]
pub struct Project {
    id: Id,
    name: String,
}

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app")
}

fn names(folder: Option<&str>) -> Result<Vec<String>> {
    let found = files::all(folder)?;
    Ok(found.into_iter().map(|entry| entry.name).collect())
}

fn status<T>(outcome: Result<T>) -> Option<u16> {
    outcome.err().map(|error| error.kind().status())
}

#[test]
fn only_what_was_given_is_there_until_it_is_taken_back() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let plans = app.stand_ins().add_folder(None, "plans");
    let may = app.stand_ins().add_file(Some(&plans), "may.txt", b"may");
    let diary = app.stand_ins().add_file(None, "diary.txt", b"mine");

    let before = app.run(|| names(None))?;
    let hidden = app.run(|| files::get(&may));
    app.stand_ins().give_file("1", &plans, false);
    let top = app.run(|| names(None))?;
    let content = app.run(|| files::get(&may)?.open()?.bytes())?;
    let other = app.run(|| files::get(&diary));
    let folders = app.run(files::granted)?;
    app.stand_ins().take_back_file("1", &plans);
    let after = app.run(|| files::get(&may));

    assert!(before.is_empty(), "{before:?}");
    assert_eq!(status(hidden), Some(404));
    assert_eq!(top, ["plans"]);
    assert_eq!(content, b"may");
    assert_eq!(status(other), Some(404));
    assert_eq!(folders.len(), 1);
    assert_eq!(
        (folders[0].folder.name.as_str(), folders[0].person.as_str()),
        ("plans", "1")
    );
    assert_eq!(status(after), Some(404));
    Ok(())
}

#[test]
fn a_folder_is_listed_by_name_in_pages() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let plans = app.stand_ins().add_folder(None, "plans");
    for name in ["c.txt", "a.txt", "b.txt"] {
        app.stand_ins().add_file(Some(&plans), name, b"x");
    }
    for number in 0..250 {
        app.stand_ins()
            .add_file(Some(&plans), &format!("n{number:03}"), b"x");
    }
    app.stand_ins().give_file("1", &plans, false);

    let first = app.run(|| files::children(Some(&plans), None, 2))?;
    let second = app.run(|| files::children(Some(&plans), first.next.as_deref(), 2))?;
    let all = app.run(|| names(Some(&plans)))?;
    let most = app.run(|| files::children(Some(&plans), None, 1000))?;

    let listed: Vec<&str> = first
        .entries
        .iter()
        .chain(&second.entries)
        .map(|e| e.name.as_str())
        .collect();
    assert_eq!(listed, ["a.txt", "b.txt", "c.txt", "n000"]);
    assert_eq!(all.len(), 253);
    assert_eq!(most.entries.len(), 200);
    Ok(())
}

#[test]
fn writing_needs_a_folder_given_for_changes_and_a_fresh_version() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let plans = app.stand_ins().add_folder(None, "plans");
    app.stand_ins().add_file(Some(&plans), "may.txt", b"may");
    app.stand_ins().give_file("1", &plans, false);
    let june = |name: &str| -> Result<files::Entry> {
        let content = blobs::store(name, "text/plain", b"june")?;
        files::create(&plans, name, &content)
    };

    let read_only = app.run(|| june("june.txt"));
    app.stand_ins().give_file("1", &plans, true);
    let created = app.run(|| june("june.txt"))?;
    let taken = app.run(|| june("may.txt"));
    let after_a_change = app.run(|| {
        Project::insert(NewProject { name: "one".into() })?;
        june("july.txt")
    });
    let saved_first = app.run(|| {
        Project::insert(NewProject { name: "two".into() })?;
        db::save()?;
        june("july.txt")
    });
    let replaced = app.run(|| {
        let content = blobs::store("june.txt", "text/plain", b"June")?;
        created.replace(&content)
    })?;
    let stale = app.run(|| {
        let content = blobs::store("june.txt", "text/plain", b"JUNE")?;
        created.replace(&content)
    });

    assert_eq!(status(read_only), Some(403));
    assert!(created.writable);
    assert_eq!(status(taken), Some(409));
    assert_eq!(status(after_a_change), Some(422));
    assert!(saved_first.is_ok(), "{saved_first:?}");
    assert_ne!(replaced.version, created.version);
    assert_eq!(status(stale), Some(409));
    Ok(())
}

#[test]
fn another_person_sees_only_what_is_also_shared_with_them() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    app.stand_ins().add_person("2", "Robin");
    let plans = app.stand_ins().add_folder(None, "plans");
    app.stand_ins().give_file("1", &plans, true);

    app.sign_in("2", "Robin");
    let hidden = app.run(|| files::get(&plans));
    app.stand_ins()
        .share_file(&plans, Grantee::User("2".into()), false);
    let seen = app.run(|| files::get(&plans))?;

    assert_eq!(status(hidden), Some(404));
    assert!(!seen.writable);
    Ok(())
}

#[test]
fn one_call_opens_64_files_at_most() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let file = app.stand_ins().add_file(None, "a.txt", b"a");
    app.stand_ins().give_file("1", &file, false);
    let open = |times: usize| (0..times).try_for_each(|_| files::open(&file).map(drop));

    let within = app.run(|| open(64));
    let over = app.run(|| open(65));

    assert!(within.is_ok());
    assert_eq!(status(over), Some(429));
    Ok(())
}

fn save(entry: &files::Entry, text: &str, running: bool) -> Result<files::Entry> {
    let content = blobs::store("may.txt", "text/plain", text.as_bytes())?;
    match running {
        true => entry.autosave(&content),
        false => entry.replace(&content),
    }
}

#[test]
fn autosaves_replace_one_running_version() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let may = app.stand_ins().add_file(None, "may.txt", b"one");
    app.stand_ins().give_file("1", &may, true);

    let entry = app.run(|| files::get(&may))?;
    let entry = app.run(|| save(&entry, "two", true))?;
    let entry = app.run(|| save(&entry, "three", true))?;
    app.stand_ins().pass_time(Duration::from_secs(14 * 60));
    let entry = app.run(|| save(&entry, "four", true))?;
    app.stand_ins().pass_time(Duration::from_secs(16 * 60));
    let entry = app.run(|| save(&entry, "five", true))?;
    let entry = app.run(|| save(&entry, "six", false))?;
    app.run(|| save(&entry, "seven", true))?;

    let versions = app.stand_ins().file_versions(&may);
    let texts: Vec<&[u8]> = versions.iter().map(Vec::as_slice).collect();
    assert_eq!(texts, [&b"one"[..], b"four", b"five", b"six", b"seven"]);
    Ok(())
}

#[test]
fn a_file_of_which_only_the_end_changed_keeps_its_start() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let may = app.stand_ins().add_file(None, "may.txt", b"one two");
    app.stand_ins().give_file("1", &may, true);
    let blob = |text: &str| blobs::store("end", "text/plain", text.as_bytes());

    let old = app.run(|| files::get(&may))?;
    let grown = app.run(|| old.autosave_end(7, &blob(" three")?))?;
    let stale = app.run(|| old.autosave_end(7, &blob("!")?));
    let beyond = app.run(|| grown.replace_end(14, &blob("!")?));
    let kept = app.run(|| grown.replace_end(4, &blob("four")?))?;

    assert_eq!((grown.size, kept.size), (13, 8));
    assert_eq!(status(stale), Some(409));
    assert_eq!(status(beyond), Some(422));
    let versions = app.stand_ins().file_versions(&may);
    let texts: Vec<&[u8]> = versions.iter().map(Vec::as_slice).collect();
    assert_eq!(texts, [&b"one two"[..], b"one two three", b"one four"]);
    Ok(())
}
