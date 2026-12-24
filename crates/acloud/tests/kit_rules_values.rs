#![cfg(feature = "testing")]
//! One value crosses the server in at most 1 MiB. The test app holds the same
//! line, and `Blob::read` never meets it.

use std::path::Path;

use acloud::blobs;
use acloud::prelude::*;
use acloud::testing::TestApp;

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
        let room = acloud::chat::create(&acloud::chat::NewRoom {
            name: text.clone(),
            key: "k".to_owned(),
            ..Default::default()
        })?;
        Ok(room)
    });

    assert_eq!(status(refused), Some(429));
    Ok(())
}
