//! A preview picture follows the rules of the server.

use acloud::testing::TestApp;
use acloud::{ErrorKind, Result, blobs, files};

const PICTURE: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01";

fn picture(bytes: &[u8]) -> Result<blobs::Blob> {
    blobs::store("p.png", "image/png", bytes)
}

#[test]
fn only_a_current_picture_of_a_file_given_for_changes_is_shown() -> Result<()> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    let letter = app.stand_ins().add_file(None, "letter.docx", b"text");

    app.stand_ins().give_file("1", &letter, false);
    let reading = app.run(|| files::get(&letter)?.set_preview(&picture(PICTURE)?));
    app.stand_ins().give_file("1", &letter, true);
    let stale = app.run(|| files::set_preview(&letter, &picture(PICTURE)?, "older"));
    let other = app.run(|| files::get(&letter)?.set_preview(&picture(b"<svg/>")?));
    let before = app.stand_ins().preview(&letter).is_some();
    app.run(|| files::get(&letter)?.set_preview(&picture(PICTURE)?))?;

    let kind = |refused: Result<()>| refused.map_err(|error| error.kind());
    assert_eq!(kind(reading), Err(ErrorKind::Denied));
    assert_eq!(kind(stale), Err(ErrorKind::Conflict));
    assert_eq!(kind(other), Err(ErrorKind::Invalid));
    assert!(!before);
    assert_eq!(app.stand_ins().preview(&letter), Some(PICTURE));
    Ok(())
}
