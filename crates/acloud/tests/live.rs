#![cfg(feature = "testing")]
//! The room several people work in at once, as a test sees it.

use acloud::prelude::*;
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

#[acloud::resource("view", "edit", "share", live(read = "view", write = "edit"))]
struct Board;

#[acloud::resource("view")]
struct Still;

#[test]
fn who_may_edit_fills_the_room_and_who_may_view_only_reads() -> Result<()> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    app.sign_in("ada", "Ada");
    app.run(|| {
        Board::item(1).register()?;
        Board::item(1).share(&Grantee::User("bo".into()), &["view"])?;
        assert!(Board::item(1).live().seed("first")?);
        assert!(!Board::item(1).live().seed("second")?);
        Ok(())
    })?;

    app.sign_in("bo", "Bo");
    app.run(|| {
        let held = Board::item(1).live().read()?;
        assert_eq!(held.snapshot.as_deref(), Some("first"));
        assert_eq!(held.snapshot_by.as_deref(), Some("ada"));
        assert!(Board::item(1).live().clear().is_err());
        Ok(())
    })
}

#[test]
fn a_stored_state_is_taken_back_and_clearing_never_lowers_the_version() -> Result<()> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    app.sign_in("ada", "Ada");
    app.run(|| Board::item(1).register())?;
    app.run(|| Board::item(1).live().seed("good"))?;
    app.stand_ins()
        .page_stored(&Board::item(1), "ada", "broken");

    app.run(|| {
        let room = Board::item(1);
        assert!(room.live().revert()?);
        assert_eq!(room.live().read()?.snapshot.as_deref(), Some("good"));
        let before = room.live().read()?.version;
        room.live().clear()?;
        let emptied = room.live().read()?;
        assert!(emptied.version > before);
        assert_eq!(emptied.snapshot, None);
        Ok(())
    })
}

#[test]
fn a_kind_without_live_has_no_room() -> Result<()> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    app.sign_in("ada", "Ada");

    let refused = app.run(|| Still::item(1).live().read());

    assert!(
        format!("{refused:?}").contains("declare live("),
        "{refused:?}"
    );
    Ok(())
}
