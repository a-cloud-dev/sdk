#![cfg(feature = "testing")]
//! The room several people work in at once, as a test sees it.

use acloud::prelude::*;
use acloud::sharing::{Grantee, Resource};
use acloud::testing::TestApp;
use acloud::{Error, ErrorKind};

#[acloud::resource("view", "edit", "share", live(read = "view", write = "edit"))]
struct Board;

#[acloud::resource("view")]
struct Still;

#[acloud::resource("share", to_see = "share", live(guarded))]
struct Draft;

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

fn with_a_guarded_room() -> Result<TestApp> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    app.sign_in("ada", "Ada");
    app.run(|| {
        Draft::item(1).register()?;
        Board::item(2).register()?;
        Ok(())
    })?;
    Ok(app)
}

fn enter_with(id: u64) -> Result<()> {
    Draft::item(1)
        .live()
        .guard()
        .require(&[Board::item(id).right("edit")])
        .require_to_write(&[Board::item(id).right("share")])
        .set()
}

#[test]
fn a_guarded_room_takes_its_rights_from_other_things() -> Result<()> {
    let mut app = with_a_guarded_room()?;
    app.run(|| {
        Draft::item(1).share(&Grantee::User("bo".into()), &["share"])?;
        enter_with(2)
    })?;

    app.sign_in("bo", "Bo");
    app.run(|| {
        assert!(Draft::item(1).live().read().is_err());
        Ok(())
    })?;

    app.sign_in("ada", "Ada");
    app.run(|| {
        Board::item(2).share(&Grantee::User("bo".into()), &["view", "edit"])?;
        Ok(())
    })?;

    app.sign_in("bo", "Bo");
    app.run(|| {
        Draft::item(1).live().read()?;
        assert!(Draft::item(1).live().seed("by bo").is_err());
        Ok(())
    })
}

#[test]
fn a_guard_tightens_before_the_change_and_loosens_after_it() -> Result<()> {
    let mut app = with_a_guarded_room()?;
    app.run(|| {
        let bo = Grantee::User("bo".into());
        Draft::item(1).share(&bo, &["share"])?;
        Board::item(2).share(&bo, &["view", "edit"])?;
        Ok(())
    })?;

    app.sign_in("bo", "Bo");
    app.run(|| {
        let item = Draft::item(1);
        let room = item.live();
        let lock = Board::item(2).right("edit");
        let failed = || Err::<(), _>(Error::new(ErrorKind::Invalid, "not saved"));
        let guard = || room.guard().require(std::slice::from_ref(&lock));

        assert!(guard().loosen(failed).is_err());
        assert!(room.read().is_err());
        assert!(guard().restrict(failed).is_err());
        assert!(room.read().is_ok());
        assert_eq!(guard().loosen(|| Ok(7))?, 7);
        Ok(())
    })
}

#[test]
fn a_guard_is_refused_without_the_right_to_share_or_with_what_is_not_there() -> Result<()> {
    let mut app = with_a_guarded_room()?;
    app.run(|| {
        assert!(enter_with(9).is_err());
        let foreign = Resource::new("other", "board", 2).right("edit");
        assert!(
            Draft::item(1)
                .live()
                .guard()
                .require(&[foreign])
                .set()
                .is_err()
        );
        assert!(Draft::item(1).live().guard().set().is_err());
        let board = Board::item(2);
        let not_guarded = board.live().guard();
        assert!(
            not_guarded
                .require(&[Board::item(2).right("edit")])
                .set()
                .is_err()
        );
        Ok(())
    })?;

    app.sign_in("bo", "Bo");
    app.run(|| {
        assert!(enter_with(2).is_err());
        Ok(())
    })
}
