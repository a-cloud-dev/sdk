#![cfg(feature = "testing")]

use std::path::{Path, PathBuf};

use acloud::prelude::*;
use acloud::testing::TestApp;

#[acloud::resource("view", "comment", "share")]
struct Page;

#[acloud::jobs]
mod work {
    use super::Page;
    use acloud::prelude::*;

    #[job]
    pub fn forget(page: i64) -> Result<()> {
        Page::item(page).unregister()
    }
}

fn app() -> Result<TestApp> {
    let folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app");
    TestApp::start(folder)
}

#[test]
fn a_person_asks_for_everything_they_may_do() -> Result<()> {
    let mut app = app()?;
    app.run(|| {
        Page::item(1).register()?;
        Page::item(1).share(&Grantee::User("2".into()), &["comment", "view"])?;
        Ok(())
    })?;

    let mine = app.run(|| Page::item(1).my_actions())?;
    app.sign_in("2", "Robin");
    let theirs = app.run(|| Page::item(1).my_actions())?;
    let of_nothing = app.run(|| Page::item(9).my_actions())?;

    assert_eq!(mine, ["view", "comment", "share"]);
    assert_eq!(theirs, ["view", "comment"]);
    assert!(of_nothing.is_empty());
    Ok(())
}

#[test]
fn only_a_person_changes_who_may_do_what() -> Result<()> {
    let mut app = app()?;
    app.run(|| Page::item(1).register())?;

    let refused = app.run_job("forget", "1");

    assert!(refused.is_err());
    assert!(app.run(|| Page::item(1).can("view"))?);
    Ok(())
}

#[test]
fn a_thing_goes_when_the_caller_holds_all_that_was_shared() -> Result<()> {
    let mut app = app()?;
    let robin = Grantee::User("2".into());
    app.run(|| {
        Page::item(1).register()?;
        Page::item(1).share(&robin, &["view", "share"]).map(drop)
    })?;
    app.run(|| {
        let shared = [(Grantee::User("2".into()), &["view", "share"][..])];
        Page::item(2).register_shared(&shared)
    })?;

    app.sign_in("2", "Robin");
    let of_another = app.run(|| Page::item(1).unregister());
    let of_all = app.run(|| Page::item(2).unregister());

    assert_eq!(of_another.map_err(|error| error.kind().status()), Err(403));
    assert!(of_all.is_ok());
    Ok(())
}

#[test]
fn a_thing_takes_two_hundred_shares() -> Result<()> {
    let mut app = app()?;
    app.run(|| Page::item(1).register())?;

    let outcome = app.run(|| {
        for person in 0..201 {
            Page::item(1).share(&Grantee::User(person.to_string()), &["view"])?;
        }
        Ok(())
    });

    assert_eq!(outcome.map_err(|error| error.kind().status()), Err(429));
    Ok(())
}
