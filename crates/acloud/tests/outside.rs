#![cfg(feature = "testing")]
//! Other servers are asked, and their keys kept, as far as the server allows.

use std::path::{Path, PathBuf};

use acloud::prelude::*;
use acloud::testing::TestApp;
use acloud::{db, fetch, secrets};

#[derive(Table)]
pub struct Project {
    id: Id,
    name: String,
}

const SERVER: &str = "api.example.org";
const ADDRESS: &str = "https://api.example.org/today";

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app")
}

fn app() -> Result<TestApp> {
    let mut app = TestApp::start(folder())?;
    app.stand_ins().answer("https://", 200, r#"{"n":1}"#);
    Ok(app)
}

fn status<T>(outcome: Result<T>) -> Option<u16> {
    outcome.err().map(|error| error.kind().status())
}

fn ask(address: &str) -> Result<()> {
    fetch::get(address).send().map(drop)
}

#[test]
fn a_key_goes_only_to_the_server_it_was_set_for() -> Result<()> {
    let mut app = app()?;
    app.run(|| secrets::set_for("token", "s3cret", SERVER))?;

    let allowed = app.run(|| fetch::get(ADDRESS).bearer("token").send());
    let elsewhere = app.run(|| fetch::get("https://example.com/").bearer("token").send());
    let unset = app.run(|| fetch::get(ADDRESS).secret_header("x-key", "other").send());

    assert!(allowed.is_ok(), "{allowed:?}");
    assert_eq!(status(elsewhere), Some(403));
    assert_eq!(status(unset), Some(403));
    Ok(())
}

#[test]
fn a_key_of_a_request_that_fails_is_not_kept() -> Result<()> {
    let mut app = app()?;

    let failed = app.run(|| -> Result<()> {
        Project::insert(NewProject { name: "one".into() })?;
        secrets::set_for("token", "s3cret", SERVER)?;
        assert!(secrets::is_set("token")?);
        Err(Error::not_found())
    });
    let kept = app.run(|| secrets::is_set("token"))?;

    assert!(failed.is_err());
    assert!(!kept);
    Ok(())
}

#[test]
fn keys_have_a_form_and_a_number() -> Result<()> {
    let mut app = app()?;

    let spaced = app.run(|| secrets::set_for("My Key", "value", SERVER));
    let long = app.run(|| secrets::set_for("token", &"x".repeat(4097), SERVER));
    let lines = app.run(|| secrets::set_for("token", "a\nb", SERVER));
    let full =
        app.run(|| (0..200).try_for_each(|n| secrets::set_for(&format!("k{n}"), "v", SERVER)));
    let over = app.run(|| secrets::set_for("one-more", "v", SERVER));
    let replaced = app.run(|| secrets::set_for("k1", "w", SERVER));

    assert_eq!(status(spaced), Some(422));
    assert_eq!(status(long), Some(422));
    assert_eq!(status(lines), Some(422));
    assert!(full.is_ok() && replaced.is_ok());
    assert_eq!(status(over), Some(429));
    Ok(())
}

#[test]
fn only_https_outside_changes_and_32_in_a_request() -> Result<()> {
    let mut app = app()?;

    let plain = app.run(|| ask("http://api.example.org/"));
    let after_a_change = app.run(|| {
        Project::insert(NewProject { name: "one".into() })?;
        ask(ADDRESS)
    });
    let saved_first = app.run(|| {
        Project::insert(NewProject { name: "two".into() })?;
        db::save()?;
        ask(ADDRESS)
    });
    let within = app.run(|| (0..32).try_for_each(|_| ask(ADDRESS)));
    let over = app.run(|| (0..33).try_for_each(|_| ask(ADDRESS)));

    assert_eq!(status(plain), Some(422));
    assert_eq!(status(after_a_change), Some(422));
    assert!(saved_first.is_ok() && within.is_ok());
    assert_eq!(status(over), Some(429));
    Ok(())
}

#[test]
fn a_large_answer_arrives_as_a_blob_and_reads_the_same() -> Result<()> {
    let mut app = app()?;
    app.stand_ins()
        .answer("https://big.example.org/", 200, vec![7; 300_000]);

    let (large, length) = app.run(|| {
        let response = fetch::get("https://big.example.org/file").send()?;
        let large = matches!(response.content, fetch::Content::Blob(_));
        Ok((large, response.bytes()?.len()))
    })?;

    assert!(large);
    assert_eq!(length, 300_000);
    Ok(())
}
