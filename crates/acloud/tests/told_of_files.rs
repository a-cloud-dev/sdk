#![cfg(feature = "testing")]
//! A notification about a file reaches only people who may open it.

use std::path::{Path, PathBuf};

use acloud::files;
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

fn app() -> Result<TestApp> {
    let folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app");
    let mut app = TestApp::start(folder)?;
    app.stand_ins().add_person("2", "Robin");
    Ok(app)
}

fn tell(id: &str, people: &[&str]) -> Result<u32> {
    let plan = files::get(id)?;
    let people: Vec<String> = people.iter().map(|&person| person.into()).collect();
    Notification::new("due", &plan, format!("/edit/{id}")).send(&people)
}

#[test]
fn who_may_not_open_the_file_does_not_hear_of_it() -> Result<()> {
    let mut app = app()?;
    let plan = app.stand_ins().add_file(None, "plan.pdf", b"plan");
    app.stand_ins().give_file("1", &plan, false);

    assert_eq!(app.run(|| tell(&plan, &["1", "2"]))?, 1);
    app.stand_ins()
        .share_file(&plan, Grantee::User("2".into()), false);
    assert_eq!(app.run(|| tell(&plan, &["1", "2"]))?, 2);
    Ok(())
}

#[test]
fn a_file_is_not_told_to_everyone_and_one_not_given_not_at_all() -> Result<()> {
    let mut app = app()?;
    let plan = app.stand_ins().add_file(None, "plan.pdf", b"plan");
    let about = Subject::new("files.entry", &plan);

    let hidden = app.run(|| Notification::new("due", about.clone(), "/").send(&["1".into()]));
    app.stand_ins().give_file("1", &plan, false);
    let all = app.run(|| {
        let plan = files::get(&plan)?;
        Notification::new("due", &plan, "/").send_to_everyone()
    });

    assert_eq!(hidden.err().map(|error| error.kind().status()), Some(404));
    assert!(all.is_err());
    Ok(())
}
