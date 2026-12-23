#![cfg(feature = "testing")]
//! A part of a request can fail without undoing the rest.

use std::path::{Path, PathBuf};

use acloud::prelude::*;
use acloud::testing::TestApp;
use acloud::{Timestamp, db, search};

#[acloud::resource("view")]
#[derive(Table)]
pub struct Project {
    id: Id,
    name: String,
}

fn app() -> Result<TestApp> {
    let folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app");
    TestApp::start(folder)
}

fn add(name: &str) -> Result<()> {
    Project::insert(NewProject { name: name.into() }).map(drop)
}

fn index(id: &str) -> Result<()> {
    search::put(&[search::Entry {
        id: id.into(),
        about: vec![Subject::new("project", 1)],
        title: id.into(),
        text: String::new(),
        path: "/".into(),
        changed_at: Timestamp::now(),
    }])
}

fn names() -> Result<Vec<String>> {
    let found = Project::query().order_by(Project::ID).all()?;
    Ok(found.into_iter().map(|project| project.name).collect())
}

#[test]
fn a_failed_attempt_is_undone_and_the_rest_stays() -> Result<()> {
    let mut app = app()?;

    app.run(|| {
        add("before")?;
        let failed: Result<()> = db::attempt(|| {
            add("undone")?;
            index("undone")?;
            Err(Error::not_found())
        });
        assert_eq!(failed.map_err(|error| error.kind().status()), Err(404));
        db::attempt(|| index("kept"))?;
        add("after")
    })?;

    assert_eq!(app.run(names)?, ["before", "after"]);
    assert_eq!(app.stand_ins().search.keys().collect::<Vec<_>>(), ["kept"]);
    Ok(())
}

#[test]
fn a_statement_that_fails_inside_does_not_spoil_the_request() -> Result<()> {
    let mut app = app()?;

    app.run(|| {
        add("one")?;
        let twice = db::attempt(|| add("one"));
        assert_eq!(twice.map_err(|error| error.kind().status()), Err(409));
        let swallowed = db::attempt(|| {
            let _ = add("one");
            Ok(())
        });
        assert_eq!(swallowed.map_err(|error| error.kind().status()), Err(409));
        add("two")
    })?;

    assert_eq!(app.run(names)?, ["one", "two"]);
    Ok(())
}

#[test]
fn attempts_nest_and_do_not_save() -> Result<()> {
    let mut app = app()?;

    let saved = app.run(|| {
        db::attempt(|| {
            add("outer")?;
            let inner: Result<()> = db::attempt(|| {
                add("inner")?;
                Err(Error::denied())
            });
            assert!(inner.is_err());
            db::save()
        })
    });
    app.run(|| {
        db::attempt(|| {
            add("outer")?;
            db::attempt(|| add("inner"))
        })
    })?;

    assert!(saved.is_err());
    assert_eq!(app.run(names)?, ["outer", "inner"]);
    Ok(())
}
