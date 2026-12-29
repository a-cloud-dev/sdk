#![cfg(feature = "testing")]
//! One value crosses the server in at most 1 MiB. The test app holds the same
//! line, and `Blob::read` never meets it.

use std::io::Read;
use std::path::Path;

use acloud::mail::{self, Address, Draft};
use acloud::prelude::*;
use acloud::testing::TestApp;
use acloud::{blobs, fetch, files};

const MIB: usize = 1024 * 1024;

fn app() -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))
}

fn status<T>(outcome: Result<T>) -> Option<u16> {
    outcome.err().map(|error| error.kind().status())
}

#[test]
fn any_length_of_a_blob_is_read() -> Result<()> {
    let mut app = app()?;
    let content = (0..3 * MIB).map(|at| (at % 251) as u8).collect::<Vec<_>>();

    let read = app.run(|| {
        let blob = blobs::store("a.bin", "application/octet-stream", &content)?;
        Ok((
            blob.read(0, 3 * MIB as u32)?,
            blob.read(5, MIB as u32)?,
            blob.read(3 * MIB as u64 - 2, 100)?,
        ))
    })?;

    assert!(read.0 == content, "the whole content");
    assert!(read.1 == content[5..5 + MIB], "one MiB from byte 5");
    assert_eq!(read.2, content[3 * MIB - 2..]);
    Ok(())
}

#[test]
fn a_value_over_a_mib_is_refused_on_the_way_in() -> Result<()> {
    let mut app = app()?;
    let text = "t".repeat(MIB);

    let refused = app.run(|| {
        let me = mail::identities()?.remove(0).address;
        let mut draft = Draft::from(me);
        draft
            .recipients
            .push(Address::named(text.clone(), "robin@example.org"));
        draft.send("k")
    });

    assert_eq!(status(refused), Some(429));
    Ok(())
}

#[acloud::resource("view", live(read = "view", write = "view"))]
struct Page;

#[test]
fn a_live_document_is_read_and_seeded_up_to_8_mib() -> Result<()> {
    let mut app = app()?;

    for (number, size) in [(1, MIB), (2, 5 * MIB), (3, 8 * MIB)] {
        let state = "\u{e9}".repeat(size / 2);
        let (seeded, again, held) = app.run(|| {
            Page::item(number).register()?;
            let room = Page::item(number);
            let seeded = room.live().seed(&state)?;
            let again = room.live().seed("late")?;
            Ok((seeded, again, room.live().read()?))
        })?;

        assert!(seeded && !again, "{size}");
        assert!(held.snapshot.as_deref() == Some(state.as_str()), "{size}");
    }
    let refused = app.run(|| {
        Page::item(4).register()?;
        Page::item(4).live().seed(&"x".repeat(8 * MIB + 1))
    });

    assert_eq!(status(refused), Some(422));
    Ok(())
}

#[test]
fn a_file_and_an_answer_over_a_mib_are_read_as_a_whole() -> Result<()> {
    let mut app = app()?;
    let content = (0..5 * MIB).map(|at| (at % 251) as u8).collect::<Vec<_>>();
    let id = app.stand_ins().add_file(None, "scan.pdf", &content);
    app.stand_ins().give_file("1", &id, true);
    app.stand_ins()
        .answer("https://api.example.org/scan", 200, content.clone());

    let (file, answer, by_reader) = app.run(|| {
        let opened = files::open(&id)?;
        let mut by_reader = Vec::new();
        opened.reader().read_to_end(&mut by_reader)?;
        let answer = fetch::get("https://api.example.org/scan").send()?;
        Ok((opened.bytes()?, answer.bytes()?, by_reader))
    })?;

    assert!(file == content, "the file");
    assert!(answer == content, "the answer");
    assert!(by_reader == content, "the file, piece by piece");
    Ok(())
}
