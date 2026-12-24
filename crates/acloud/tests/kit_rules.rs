#![cfg(feature = "testing")]
//! What the server refuses and `refusals/` cannot ask with one person and no
//! other service.

use std::path::Path;

use acloud::prelude::*;
use acloud::testing::TestApp;
use acloud::{blobs, db, directory, files, secrets};

fn app() -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))
}

fn status<T>(outcome: Result<T>) -> Option<u16> {
    outcome.err().map(|error| error.kind().status())
}

#[test]
fn a_blob_that_is_not_kept_is_gone_after_the_call() -> Result<()> {
    let mut app = app()?;
    let passing = app.run(|| blobs::store("a.txt", "text/plain", b"a"))?;
    let kept = app.run(|| {
        let blob = blobs::store("b.txt", "text/plain", b"b")?;
        blob.keep()?;
        Ok(blob)
    })?;

    let gone = app.run(|| passing.bytes());
    let there = app.run(|| kept.bytes())?;

    assert_eq!(status(gone), Some(404));
    assert_eq!(there, b"b");
    Ok(())
}

#[test]
fn keeping_is_undone_with_the_changes() -> Result<()> {
    let mut app = app()?;
    let mut id = String::new();

    let outcome: Result<()> = app.run(|| {
        let blob = blobs::store("a.txt", "text/plain", b"a")?;
        id.clone_from(&blob.id);
        db::attempt(|| blob.keep())?;
        Err(Error::invalid("no"))
    });

    assert!(outcome.is_err());
    assert!(app.stand_ins().blob(&id).is_some_and(|(_, kept)| !kept));
    Ok(())
}

#[test]
fn the_content_of_a_file_is_not_kept_and_its_names_are_those_of_files() -> Result<()> {
    let mut app = app()?;
    let folder = app.stand_ins().add_folder(None, "data");
    let file = app.stand_ins().add_file(Some(&folder), "a.txt", b"hello");
    app.stand_ins().give_file("1", &folder, true);

    let kept = app.run(|| files::open(&file)?.keep());
    let named = app.run(|| {
        let content = blobs::store("b.txt", "text/plain", b"b")?;
        files::create(&folder, "a/b.txt", &content)
    });

    assert_eq!(status(kept), Some(403));
    assert_eq!(status(named), Some(422));
    Ok(())
}

#[acloud::resource("view", live(read = "view", write = "view"))]
struct Canvas;

#[test]
fn a_snapshot_is_8_mib_and_the_directory_answers_50() -> Result<()> {
    let mut app = app()?;
    for number in 0..60 {
        app.stand_ins().add_person(&number.to_string(), "Grace");
    }

    let large = app.run(|| {
        Canvas::item(1).register()?;
        Canvas::item(1)
            .live()
            .seed(&"x".repeat(8 * 1024 * 1024 + 1))
    });
    let found = app.run(|| directory::find("grace", 100))?;

    assert_eq!(status(large), Some(422));
    assert_eq!(found.len(), 50);
    Ok(())
}

#[test]
fn keys_count_in_a_transaction() -> Result<()> {
    let mut app = app()?;

    let many = app.run(|| {
        db::attempt(|| Ok(()))?;
        (0..1001).try_for_each(|_| secrets::remove("key"))
    });

    assert_eq!(status(many), Some(429));
    Ok(())
}
