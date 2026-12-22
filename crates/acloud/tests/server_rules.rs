#![cfg(feature = "testing")]
//! What the server refuses, a local test refuses too.

use std::path::Path;

use acloud::db;
use acloud::peer::stand_in;
use acloud::prelude::*;
use acloud::testing::TestApp;

#[derive(Table)]
pub struct Note {
    id: Id,
    title: String,
    done: bool,
}

#[get("/many", read_only)]
fn many() -> Result<Json<usize>> {
    for _ in 0..10_100 {
        let _ignored = Note::query().count();
    }
    Ok(Json(0))
}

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

#[test]
fn a_request_makes_at_most_10_000_platform_calls() -> Result<()> {
    let mut app = app("tests/app")?;

    let within = app.run(|| (0..9_990).try_for_each(|_| Note::query().count().map(drop)));
    let beyond = refusal(&mut app, || {
        (0..10_001).try_for_each(|_| Note::query().count().map(drop))
    });
    let ignored = app.get("/many");
    let afterwards = app.run(|| Note::query().count());

    assert!(within.is_ok(), "{within:?}");
    assert!(beyond.contains("10,000 platform calls"), "{beyond}");
    assert_eq!(
        ignored.status, 500,
        "a plugin that ignores the error still fails"
    );
    assert!(String::from_utf8_lossy(&ignored.body).contains("10,000 platform calls"));
    assert!(
        afterwards.is_ok(),
        "the count starts again with each request"
    );
    Ok(())
}

#[test]
fn what_was_changed_before_a_limit_is_not_saved() -> Result<()> {
    let mut app = app("tests/app")?;

    let beyond = app.run(|| {
        Note::insert(NewNote {
            title: "kept?".into(),
            done: false,
        })?;
        for _ in 0..10_000 {
            let _ignored = Note::query().count();
        }
        Ok(())
    });

    assert!(beyond.is_err());
    assert_eq!(app.run(|| Note::query().count())?, 0);
    Ok(())
}

#[test]
fn a_request_calls_other_plugins_at_most_256_times() -> Result<()> {
    let mut app = app("tests/app")?;
    app.stand_ins().peer("other::ping", |(): ()| Ok(()));
    let ping = || stand_in::<(), ()>("other::ping", || ()).unwrap_or(Ok(()));

    let within = app.run(|| (0..256).try_for_each(|_| ping()));
    let beyond = refusal(&mut app, || (0..257).try_for_each(|_| ping()));

    assert!(within.is_ok(), "{within:?}");
    assert!(beyond.contains("256 calls to other plugins"), "{beyond}");
    Ok(())
}

#[test]
fn a_statement_answers_at_most_5000_rows_and_512_kib() -> Result<()> {
    let mut app = app("tests/app")?;
    app.run(|| {
        db::statement(
            r#"INSERT INTO "note" ("title", "done")
               SELECT concat(a.x, b.x, c.x, d.x), false
               FROM (VALUES ('0'), ('1'), ('2'), ('3'), ('4'), ('5'), ('6'), ('7'), ('8'), ('9')) AS a(x),
                    (VALUES ('0'), ('1'), ('2'), ('3'), ('4'), ('5'), ('6'), ('7'), ('8'), ('9')) AS b(x),
                    (VALUES ('0'), ('1'), ('2'), ('3'), ('4'), ('5'), ('6'), ('7'), ('8'), ('9')) AS c(x),
                    (VALUES ('0'), ('1'), ('2'), ('3'), ('4'), ('5')) AS d(x)"#,
        )
        .execute()
    })?;

    let rows = refusal(&mut app, || Note::query().all());
    let bytes = refusal(&mut app, || {
        let long = "x".repeat(600 * 1024);
        db::statement("SELECT CAST($1 AS text)")
            .bind(long)
            .rows::<(String,)>()
    });

    assert!(rows.contains("more than 5,000 rows"), "{rows}");
    assert!(bytes.contains("more than 512 KiB"), "{bytes}");
    Ok(())
}
