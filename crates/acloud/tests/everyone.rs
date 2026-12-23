#![cfg(feature = "testing")]
//! Sharing with everyone, telling everyone, and finding one's own entries.

use std::path::{Path, PathBuf};

use acloud::Timestamp;
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::search;
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

#[acloud::resource("view", "share")]
struct Folder;

fn app() -> Result<TestApp> {
    let folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app");
    let mut app = TestApp::start(folder)?;
    app.stand_ins().add_person("2", "Robin");
    app.stand_ins().add_person("3", "Grace");
    Ok(app)
}

fn entry(id: &str, folder: i64, title: &str, text: &str) -> search::Entry {
    search::Entry {
        id: id.into(),
        about: vec![Subject::new("folder", folder)],
        title: title.into(),
        text: text.into(),
        path: format!("/{id}"),
        changed_at: Timestamp::now(),
    }
}

fn found(query: &str) -> Result<Vec<String>> {
    let hits = search::find(query, None, 10)?;
    Ok(hits.into_iter().map(|hit| hit.id).collect())
}

#[test]
fn what_is_shared_with_everyone_is_everyones_to_see_and_hear_about() -> Result<()> {
    let mut app = app()?;
    app.run(|| {
        Folder::item(1).register()?;
        Folder::item(2).register()?;
        Folder::item(1).share(&Grantee::Everyone, &["view"])?;
        Ok(())
    })?;

    let told = app.run(|| {
        Notification::new("done", Subject::new("folder", 1), "/")
            .argument("title", "Plans")
            .send_to_everyone()
    })?;
    let told_about_the_private = app.run(|| {
        Notification::new("done", Subject::new("folder", 2), "/")
            .argument("title", "Mine")
            .send_to_everyone()
    })?;
    app.sign_in("2", "Robin");
    let seen = app.run(|| Ok((Folder::item(1).can("view")?, Folder::item(2).can("view")?)))?;

    assert_eq!(told, 3);
    assert_eq!(told_about_the_private, 1);
    assert_eq!(seen, (true, false));
    Ok(())
}

#[test]
fn a_plugin_finds_its_own_entries_the_person_may_see() -> Result<()> {
    let mut app = app()?;
    app.run(|| {
        Folder::item(1).register()?;
        Folder::item(2).register()?;
        Folder::item(1).share(&Grantee::Everyone, &["view"])?;
        let entries = [
            entry(
                "minutes",
                1,
                "Weekly minutes",
                "We talked about the harbour.",
            ),
            entry("harbour", 1, "Harbour plan", "Cranes and quays."),
            entry("secret", 2, "Harbour budget", "Money."),
        ];
        let later = (1..).map(Timestamp::from_unix_seconds);
        let entries = entries.into_iter().zip(later);
        let entries = entries.map(|(entry, changed_at)| search::Entry {
            changed_at,
            ..entry
        });
        search::put(&entries.collect::<Vec<_>>())
    })?;

    let own = app.run(|| found("harb"))?;
    let by_word = app.run(|| found("talked harbour"))?;
    let only_one = app.run(|| Ok(search::find("harbour", None, 1)?.len()))?;
    let narrowed = app.run(|| {
        let about = Subject::new("folder", 2);
        Ok(search::find("harbour", Some(&about), 10)?.len())
    })?;
    let nothing = app.run(|| found(" - "))?;
    app.sign_in("2", "Robin");
    let theirs = app.run(|| search::find("harbour", None, 10))?;

    assert_eq!(own, ["secret", "harbour"]);
    assert_eq!(by_word, ["minutes"]);
    assert_eq!((only_one, narrowed), (1, 1));
    assert!(nothing.is_empty(), "{nothing:?}");
    let ids: Vec<&str> = theirs.iter().map(|hit| hit.id.as_str()).collect();
    assert_eq!(ids, ["harbour", "minutes"]);
    assert_eq!(theirs[1].snippet, "We talked about the harbour.");
    Ok(())
}
