#![cfg(feature = "testing")]
//! What the server refuses, a local test refuses too.

use std::path::Path;

use acloud::db;
use acloud::prelude::*;
use acloud::testing::TestApp;

fn app(folder: &str) -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join(folder))
}

fn refusal<T>(app: &mut TestApp, work: impl FnOnce() -> Result<T>) -> String {
    let outcome = app.run(work).err();
    outcome.map_or_else(String::new, |error| format!("{error:?}"))
}

#[test]
fn a_statement_the_server_refuses_fails_in_a_test() -> Result<()> {
    let mut app = app("tests/app")?;

    let slept = refusal(&mut app, || {
        db::statement("SELECT pg_sleep(1)::text").rows::<(String,)>()
    });
    let dropped = refusal(&mut app, || db::statement(r#"DROP TABLE "note""#).execute());
    let two = refusal(&mut app, || db::statement("SELECT 1; SELECT 2").execute());

    assert!(slept.contains("pg_sleep is reserved"), "{slept}");
    assert!(dropped.contains("only SELECT, INSERT"), "{dropped}");
    assert!(two.contains("without a semicolon"), "{two}");
    Ok(())
}

#[test]
fn a_migration_the_server_refuses_does_not_start() {
    let refused = app("tests/refused").err();
    let message = refused.map_or_else(String::new, |error| format!("{error:?}"));

    assert!(message.contains("0001_initial.sql"), "{message}");
    assert!(message.contains("null is not allowed"), "{message}");
}
