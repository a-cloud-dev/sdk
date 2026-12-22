#![cfg(feature = "testing")]
//! Wide rows, and the names a test needs.

use std::path::Path;

use acloud::db;
use acloud::prelude::*;
use acloud::testing::{Response, TestApp};

#[get("/ping", read_only)]
fn ping() -> Result<Json<bool>> {
    Ok(Json(true))
}

type Wide = (
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    Option<String>,
);

#[test]
fn a_row_has_up_to_sixteen_columns() -> Result<()> {
    let mut app = TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))?;

    let found = app.run(|| {
        db::statement("SELECT 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 'last'")
            .rows::<Wide>()
    })?;
    let answer: Response = app.get("/ping");

    assert_eq!(found[0].14, 15);
    assert_eq!(found[0].15.as_deref(), Some("last"));
    assert_eq!(answer.status, 200);
    Ok(())
}
