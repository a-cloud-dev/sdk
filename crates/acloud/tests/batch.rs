#![cfg(feature = "testing")]
//! Many rows stored in one call.

use std::path::Path;

use acloud::prelude::*;
use acloud::testing::TestApp;

#[derive(Table)]
pub struct Note {
    id: Id,
    title: String,
    done: bool,
    rank: Option<i32>,
    version: Version,
}

#[derive(Table)]
pub struct Project {
    id: Id,
    name: String,
}

fn app() -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))
}

fn note(at: usize, text: &str) -> NewNote {
    NewNote {
        title: format!("{at} {text}"),
        done: at.is_multiple_of(2),
        rank: at.is_multiple_of(3).then_some(1),
    }
}

#[test]
fn rows_are_stored_and_answered_in_order() -> Result<()> {
    let mut app = app()?;

    let stored = app.run(|| Note::insert_all((0..12_000).map(|at| note(at, "x"))))?;

    assert_eq!(stored.len(), 12_000);
    assert!(
        stored
            .iter()
            .enumerate()
            .all(|(at, n)| n.title == format!("{at} x"))
    );
    assert_eq!(stored[3].rank, Some(1));
    assert_eq!(stored[1].rank, None);
    assert_eq!(app.run(|| Note::query().count())?, 12_000);
    Ok(())
}

#[test]
fn large_rows_are_split_so_that_each_statement_stays_within_the_limits() -> Result<()> {
    let mut app = app()?;
    let long = "y".repeat(4_000);

    let stored = app.run(|| Note::insert_all((0..400).map(|at| note(at, &long))))?;

    assert_eq!(stored.len(), 400);
    Ok(())
}

#[test]
fn no_rows_need_no_call_and_one_wrong_row_stores_none() -> Result<()> {
    let mut app = app()?;

    let none = app.run(|| Project::insert_all(Vec::<NewProject>::new()))?;
    let twice = app.run(|| {
        let names = (0..3_000).chain([7]);
        Project::insert_all(names.map(|at| NewProject {
            name: at.to_string(),
        }))
    });

    assert!(none.is_empty());
    assert_eq!(twice.err().map(|e| e.kind().status()), Some(409));
    assert_eq!(app.run(|| Project::query().count())?, 0);
    Ok(())
}
