#![cfg(feature = "testing")]
//! What the server refuses of sharing, a local test refuses too. Most of it
//! needs a second person.

use std::path::Path;

use acloud::prelude::*;
use acloud::sharing;
use acloud::testing::TestApp;

#[acloud::resource("view", "edit", "share")]
struct Board;

fn app() -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))
}

fn status<T>(outcome: Result<T>) -> Option<u16> {
    outcome.err().map(|error| error.kind().status())
}

fn user(id: &str) -> Grantee {
    Grantee::User(id.to_owned())
}

#[test]
fn nobody_gives_or_takes_what_they_do_not_hold() -> Result<()> {
    let mut app = app()?;
    let edit = app.run(|| {
        Board::item(1).register()?;
        Board::item(1).share(&user("2"), &["view", "share"])?;
        Board::item(1).share(&user("3"), &["view", "edit"])
    })?;

    app.sign_in("2", "Robin");
    let given = app.run(|| Board::item(1).share(&user("4"), &["view", "edit"]));
    let taken = app.run(|| sharing::revoke(edit.id));
    let held = app.run(|| Board::item(1).share(&user("4"), &["view"]));
    let moved = app.run(|| Board::item(1).transfer("2"));

    assert_eq!(status(given), Some(403));
    assert_eq!(status(taken), Some(403));
    assert_eq!(status(held), None);
    assert_eq!(status(moved), Some(403));
    Ok(())
}

#[test]
fn a_shared_thing_keeps_someone_who_may_share_it() -> Result<()> {
    let mut app = app()?;

    let nobody = app.run(|| Board::item(1).register_shared(&[(user("1"), &["view"])]));
    let last = app.run(|| {
        Board::item(2).register_shared(&[(user("1"), &["view", "share"])])?;
        Board::item(2).share(&user("1"), &["view"])
    });
    let emptied = app.run(|| {
        Board::item(3).register_shared(&[(user("1"), &["view", "share"])])?;
        let only = Board::item(3).shares()?.remove(0);
        sharing::revoke(only.id)
    });

    assert_eq!(status(nobody), Some(409));
    assert_eq!(status(last), Some(409));
    assert_eq!(status(emptied), Some(409));
    Ok(())
}

#[test]
fn a_thing_names_everyone_who_may_do_something_with_it() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().add_person("10", "Edith");
    app.stand_ins().add_group("5", "Team", &["3", "2"]);
    let team = Grantee::Group("5".to_owned());
    app.run(|| {
        Board::item(1).register()?;
        Board::item(1).share(&team, &["view"]).map(drop)
    })?;

    let view = app.run(|| Board::item(1).people("view"))?;
    let share = app.run(|| Board::item(1).people("share"))?;
    let all = app.run(|| Board::item(1).people_and_actions())?;
    app.run(|| {
        Board::item(1)
            .share(&Grantee::Everyone, &["view"])
            .map(drop)
    })?;
    let open = app.run(|| Board::item(1).people("view"))?;
    app.sign_in("77", "Robin");
    app.run(|| Board::item(2).register())?;
    app.sign_in("1", "Ada");
    let hidden = app.run(|| Board::item(2).people("view"));
    let unknown = app.run(|| Board::item(3).people("view"));

    assert_eq!(view, ["1", "2", "3"]);
    assert_eq!(share, ["1"]);
    assert_eq!(all.len(), 3);
    assert_eq!(all[1].actions, ["view"]);
    assert_eq!(open, ["1", "2", "3", "10"]);
    assert_eq!(status(hidden), Some(404));
    assert_eq!(status(unknown), Some(404));
    Ok(())
}

#[test]
fn a_share_names_some_actions_of_a_thing_with_a_short_id() -> Result<()> {
    let mut app = app()?;
    app.run(|| Board::item(1).register())?;

    let nothing = app.run(|| Board::item(1).share(&user("2"), &[]));
    let long = app.run(|| Board::item("k".repeat(201)).register());
    let gone = app.run(|| sharing::revoke(99));
    app.sign_in("2", "Robin");
    let asked = app.run(|| Board::item(1).who_may("view", &["1".to_owned()]));

    assert_eq!(status(nothing), Some(422));
    assert_eq!(status(long), Some(422));
    assert_eq!(status(gone), Some(403));
    assert_eq!(status(asked), Some(404));
    Ok(())
}

#[test]
fn who_may_answers_only_with_people_there_are() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().add_person("10", "Edith");
    app.run(|| {
        Board::item(1).register()?;
        Board::item(1)
            .share(&Grantee::Everyone, &["view"])
            .map(drop)
    })?;
    let asked = ["10", "999", "1"].map(str::to_owned);

    let may = app.run(|| Board::item(1).who_may("view", &asked))?;

    assert_eq!(may, ["10", "1"]);
    Ok(())
}
