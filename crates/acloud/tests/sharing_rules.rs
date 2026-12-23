#![cfg(feature = "testing")]

use std::path::{Path, PathBuf};

use acloud::prelude::*;
use acloud::testing::TestApp;

#[acloud::resource("view", "edit", "share")]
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
        Page::item(1).share(&Grantee::User("2".into()), &["edit", "view"])?;
        Ok(())
    })?;

    let mine = app.run(|| Page::item(1).my_actions())?;
    app.sign_in("2", "Robin");
    let theirs = app.run(|| Page::item(1).my_actions())?;
    let of_nothing = app.run(|| Page::item(9).my_actions())?;

    assert_eq!(mine, ["view", "edit", "share"]);
    assert_eq!(theirs, ["view", "edit"]);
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
