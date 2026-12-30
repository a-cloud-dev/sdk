#![cfg(feature = "testing")]
//! Who changes job titles, and in which requests.

use std::path::Path;

use acloud::http::Method;
use acloud::pages::{Answer, done};
use acloud::prelude::*;
use acloud::serde_json::json;
use acloud::testing::TestApp;

fn promote() -> Result<()> {
    acloud::profiles::change("3").title("Boss").save()
}

#[acloud::pages]
mod screens {
    use acloud::pages::{Answer, done};
    use acloud::prelude::*;

    #[get("/look")]
    fn look() -> Result<Answer> {
        super::promote()?;
        Ok(done())
    }

    #[post("/promote")]
    fn press() -> Result<Answer> {
        super::promote()?;
        Ok(done())
    }
}

#[post("/promote")]
fn call() -> Result<()> {
    promote()
}

#[test]
fn a_title_changes_only_when_the_person_does_it_on_a_page_of_the_app() -> Result<()> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app");
    let mut app = TestApp::start(folder)?;
    app.stand_ins().add_person("3", "Grace Hopper");
    app.stand_ins().make_administrator("1");

    let looked = app.visit(Method::Get, "/look", &());
    assert_eq!(looked, Answer::Denied);
    assert_eq!(app.post("/promote", &json!({})).status, 403);
    app.called_by("calendar");
    assert!(app.run(promote).is_err());
    app.called_by("");
    assert_eq!(app.stand_ins().position("3").title, "");

    assert_eq!(app.visit(Method::Post, "/promote", &()), done());
    assert_eq!(app.stand_ins().position("3").title, "Boss");
    Ok(())
}
