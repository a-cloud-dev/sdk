#![cfg(feature = "testing")]
//! A plugin reads the files it brought in its package.

use std::io::Read as _;
use std::path::{Path, PathBuf};

use acloud::prelude::*;
use acloud::testing::TestApp;
use acloud::{package, tools};

const PIECE: usize = 1_000_000;

fn folder(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(name)
}

fn status<T>(outcome: Result<T>) -> Option<u16> {
    outcome.err().map(|error| error.kind().status())
}

fn copied(name: &str) -> std::io::Result<PathBuf> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(place.join("data"))?;
    std::fs::create_dir_all(place.join("migrations"))?;
    std::fs::write(place.join("plugin.toml"), "package_files = \"data\"\n")?;
    Ok(place)
}

#[test]
fn a_file_of_the_package_is_found_and_read_by_its_path() -> Result<()> {
    let mut app = TestApp::start(folder("brought"))?;

    app.run(|| {
        let words = package::file("words/en.txt")?;
        assert_eq!((words.path(), words.size()), ("words/en.txt", 11));
        assert_eq!(words.bytes()?, b"apple\nbear\n");
        assert_eq!(words.read(6, 4)?, b"bear");
        assert_eq!(words.read(11, 4)?, b"");
        assert_eq!(package::read("words/en.txt", 6, 100)?, b"bear\n");
        let paths = package::files()?;
        let paths: Vec<&str> = paths.iter().map(package::File::path).collect();
        assert_eq!(paths, ["words/de.txt", "words/en.txt"]);
        Ok(())
    })
}

#[test]
fn a_tool_that_only_reads_may_read_them() -> Result<()> {
    let mut app = TestApp::start(folder("brought"))?;

    app.run(|| {
        tools::run(true, || {
            let found = package::read("words/de.txt", 0, 5)?;
            assert_eq!(found, b"Apfel");
            Ok(())
        })
        .map(drop)
    })
}

#[test]
fn no_path_leads_out_of_the_folder() -> Result<()> {
    let mut app = TestApp::start(folder("brought"))?;

    for path in [
        "",
        "words",
        "../plugin.toml",
        "words/../../plugin.toml",
        "/etc/hosts",
        "./words/en.txt",
        "words//en.txt",
        "data/words/en.txt",
        "WORDS/EN.TXT",
    ] {
        let found = app.run(|| package::file(path));
        assert_eq!(status(found), Some(404), "{path}");
    }
    Ok(())
}

#[test]
fn a_plugin_that_names_no_folder_brings_nothing() -> Result<()> {
    let mut app = TestApp::start(folder("app"))?;

    assert!(app.run(package::files)?.is_empty());
    assert_eq!(status(app.run(|| package::file("en.txt"))), Some(404));
    Ok(())
}

#[test]
fn a_large_file_is_read_in_pieces_the_cloud_answers() -> Result<()> {
    let place = copied("brought-large").map_err(Error::internal)?;
    let large: Vec<u8> = (0..PIECE * 2 + 7).map(|n| (n % 251) as u8).collect();
    std::fs::write(place.join("data/large.bin"), &large).map_err(Error::internal)?;
    let mut app = TestApp::start(&place)?;

    let whole = app.run(|| package::file("large.bin")?.bytes())?;
    let calls = app.platform_calls();
    let mut streamed = Vec::new();
    app.run(|| {
        let file = package::file("large.bin")?;
        file.reader()
            .read_to_end(&mut streamed)
            .map_err(Error::internal)?;
        Ok(())
    })?;

    assert!(whole == large && streamed == large);
    assert_eq!(calls, 4);
    Ok(())
}

#[test]
fn a_file_of_another_version_is_never_mixed_in() -> Result<()> {
    let place = copied("brought-newer").map_err(Error::internal)?;
    let path = place.join("data/words.txt");
    std::fs::write(&path, "old words").map_err(Error::internal)?;
    let mut app = TestApp::start(&place)?;
    let old = app.run(|| package::file("words.txt"))?;

    std::fs::write(&path, "the new words").map_err(Error::internal)?;
    let refused = app.run(|| old.read(0, 3));
    let new = app.run(|| package::file("words.txt"))?;

    assert_eq!(status(refused), Some(409));
    assert_ne!(old.edition(), new.edition());
    Ok(())
}
