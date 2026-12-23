#![cfg(feature = "testing")]
//! `ON CONFLICT` names the columns the author declared, and nothing else.

use std::path::Path;

use acloud::db;
use acloud::prelude::*;
use acloud::testing::TestApp;

#[derive(Table)]
pub struct Project {
    id: Id,
    #[unique]
    name: String,
}

const KEEP: &str = r#"INSERT INTO "project" ("name") VALUES ($1) ON CONFLICT ("name") DO NOTHING"#;

#[test]
fn the_declared_columns_are_enough_to_name_a_conflict() -> Result<()> {
    let mut app = TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))?;
    let keep = || db::statement(KEEP).bind("same".to_owned()).execute();

    let first = app.run(keep)?;
    let second = app.run(keep)?;

    assert_eq!((first, second), (1, 0));
    Ok(())
}
