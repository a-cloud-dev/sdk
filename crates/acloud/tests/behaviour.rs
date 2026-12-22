#![cfg(feature = "testing")]

use std::path::Path;

use acloud::host::SettingValue;
use acloud::prelude::*;
use acloud::serde_json::json;
use acloud::testing::TestApp;

#[derive(Table)]
pub struct Project {
    id: Id,
    #[unique]
    name: String,
}

#[derive(Table)]
pub struct Note {
    id: Id,
    title: String,
    done: bool,
    rank: Option<i32>,
    #[references(Project)]
    project: Option<Id>,
    version: Version,
}

#[derive(Settings)]
struct Limits {
    #[setting(default = "hello")]
    greeting: String,
    #[setting(default = 3)]
    most: i64,
}

#[data]
struct Filter {
    done: Option<bool>,
}

#[get("/notes", read_only)]
fn list(filter: Query<Filter>, page: Page) -> Result<Json<Vec<Note>>> {
    let mut query = Note::query();
    if let Some(done) = filter.done {
        query = query.filter(Note::DONE.eq(done));
    }
    query.order_by("title").page(page).json()
}

#[get("/notes/{id}")]
fn show(id: Id) -> Result<Json<Note>> {
    Note::get(id).map(Json)
}

#[post("/notes")]
fn create(input: Json<NewNote>) -> Result<Json<Note>> {
    let note = Note::insert(input)?;
    if note.title == "fail" {
        return Err(Error::invalid("refused after storing"));
    }
    Ok(Json(note))
}

#[post("/sneaky", read_only)]
fn sneaky() -> Result<()> {
    Note::delete(Id::from(1))
}

#[post("/call/{when}")]
fn call(when: String) -> Result<()> {
    if when == "after" {
        create(Json(new_note("kept?")))?;
    }
    acloud::peer::call("contacts::notify", || Ok(()))
}

#[get("/greeting")]
fn greeting() -> Result<Json<(String, i64, String)>> {
    let limits = Limits::load()?;
    Ok(Json((limits.greeting, limits.most, me()?.name)))
}

#[delete("/notes/{id}")]
fn remove(id: Id) -> Result<()> {
    Note::delete(id)
}

fn new_note(title: &str) -> NewNote {
    NewNote {
        title: title.to_owned(),
        done: false,
        rank: None,
        project: None,
    }
}

fn app() -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))
}

fn titles(app: &mut TestApp, address: &str) -> Result<Vec<String>> {
    let response = app.get(address);
    assert_eq!(response.status, 200);
    let body = response.json()?;
    let rows = body.as_array().cloned().unwrap_or_default();
    Ok(rows
        .iter()
        .filter_map(|row| row["title"].as_str().map(str::to_owned))
        .collect())
}

#[test]
fn a_created_row_is_listed_with_order_filter_and_page() -> Result<()> {
    let mut app = app()?;
    for (title, done) in [("b", true), ("c", false), ("a", false)] {
        let response = app.post("/notes", &json!({ "title": title, "done": done }));
        assert_eq!(response.status, 200, "{:?}", app.log());
    }

    assert_eq!(titles(&mut app, "/notes")?, ["a", "b", "c"]);
    assert_eq!(titles(&mut app, "/notes?done=false")?, ["a", "c"]);
    assert_eq!(titles(&mut app, "/notes?offset=1&limit=1")?, ["b"]);
    Ok(())
}

#[test]
fn a_failed_request_keeps_nothing() -> Result<()> {
    let mut app = app()?;

    let response = app.post("/notes", &json!({ "title": "fail" }));

    assert_eq!(response.status, 422);
    assert_eq!(
        response.json()?,
        json!({ "error": "refused after storing" })
    );
    assert!(titles(&mut app, "/notes")?.is_empty());
    Ok(())
}

#[test]
fn statuses_tell_what_went_wrong_without_internals() -> Result<()> {
    let mut app = app()?;

    assert_eq!(app.get("/notes/9").status, 404);
    assert_eq!(app.get("/notes/nine").status, 404);
    assert_eq!(app.get("/nothing").status, 404);
    assert_eq!(app.delete("/notes").status, 405);
    assert_eq!(app.delete("/notes/9").status, 404);
    assert_eq!(app.post("/notes", &json!({})).status, 422);
    let response = app.post("/sneaky", &json!(null));
    assert_eq!(response.status, 500);
    assert_eq!(response.json()?, json!({ "error": "something went wrong" }));
    assert!(app.log().iter().any(|line| line.contains("read_only")));
    Ok(())
}

#[test]
fn a_stale_version_is_a_conflict() -> Result<()> {
    let mut app = app()?;
    let first = app.run(|| Note::insert(new_note("x")))?;

    let second = app.run(|| {
        Note {
            title: "y".to_owned(),
            ..first
        }
        .update()
    })?;
    let stale = app.run(|| {
        Note {
            version: Version::from(1),
            ..second
        }
        .update()
    });

    assert_eq!(stale.err().map(|e| e.kind().status()), Some(409));
    let kept = app.run(|| Note::query().all())?;
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].version, Version::from(2));
    assert_eq!(kept[0].title, "y");
    Ok(())
}

#[test]
fn delete_if_unchanged_respects_the_version() -> Result<()> {
    let mut app = app()?;
    let note = app.run(|| Note::insert(new_note("x")))?;
    let key = note.id;
    app.run(|| Note::get(key)?.update())?;

    let stale = app.run(|| note.delete_if_unchanged());

    assert_eq!(stale.err().map(|e| e.kind().status()), Some(409));
    app.run(|| Note::get(key)?.delete_if_unchanged())?;
    assert_eq!(app.run(|| Note::query().count())?, 0);
    Ok(())
}

#[test]
fn every_query_form_runs_on_the_database() -> Result<()> {
    let mut app = app()?;
    let project = app.run(|| {
        Project::insert(NewProject {
            name: "p".to_owned(),
        })
    })?;
    app.run(|| {
        Note::insert(NewNote {
            rank: Some(2),
            project: Some(project.id),
            ..new_note("apple")
        })?;
        Note::insert(new_note("pear"))
    })?;

    let count = |app: &mut TestApp, condition| app.run(|| Note::query().filter(condition).count());

    assert_eq!(count(&mut app, Note::RANK.eq(2))?, 1);
    assert_eq!(count(&mut app, Note::RANK.eq(None))?, 1);
    assert_eq!(count(&mut app, Note::RANK.is_not_null())?, 1);
    assert_eq!(count(&mut app, Note::PROJECT.eq(Some(project.id)))?, 1);
    assert_eq!(count(&mut app, Note::TITLE.like("app%"))?, 1);
    assert_eq!(count(&mut app, Note::TITLE.is_in(["pear", "plum"]))?, 1);
    assert_eq!(count(&mut app, Note::TITLE.is_in(Vec::<String>::new()))?, 0);
    assert_eq!(count(&mut app, Note::ID.gt(0))?, 2);
    let last = app.run(|| Note::query().order_by_desc(Note::TITLE).first())?;
    assert_eq!(last.map(|note| note.title), Some("pear".to_owned()));
    let unknown = app.run(|| Note::query().order_by("title; drop").all());
    assert_eq!(unknown.err().map(|e| e.kind().status()), Some(422));
    Ok(())
}

#[test]
fn a_duplicate_of_a_unique_value_is_a_conflict() -> Result<()> {
    let mut app = app()?;
    let insert = || {
        Project::insert(NewProject {
            name: "same".to_owned(),
        })
    };
    app.run(insert)?;

    let second = app.run(insert);

    let error = second
        .err()
        .map(|e| (e.kind().status(), e.message().to_owned()));
    assert_eq!(error.map(|(status, _)| status), Some(409));
    Ok(())
}

#[test]
fn calls_to_other_plugins_are_refused_while_changes_are_unsaved() -> Result<()> {
    let mut app = app()?;

    let response = app.post("/call/after", &json!(null));

    assert_eq!(response.status, 500);
    let log = app.log().join("\n");
    assert!(log.contains("acloud::db::save()"), "{log}");
    assert!(log.contains("behaviour.rs:"), "{log}");
    assert!(titles(&mut app, "/notes")?.is_empty());
    Ok(())
}

#[test]
fn a_call_before_the_first_change_reaches_the_local_limit() -> Result<()> {
    let mut app = app()?;

    let response = app.post("/call/before", &json!(null));

    assert_eq!(response.status, 503);
    assert!(app.log().join("\n").contains("local tests"));
    Ok(())
}

#[test]
fn settings_and_the_caller_come_from_the_server() -> Result<()> {
    let mut app = app()?;
    app.sign_in("7", "Ada");

    assert_eq!(app.get("/greeting").json()?, json!(["hello", 3, "Ada"]));
    app.set_setting("greeting", SettingValue::Text("hi".to_owned()));
    assert_eq!(app.get("/greeting").json()?, json!(["hi", 3, "Ada"]));
    Ok(())
}

#[test]
fn sharing_is_not_pretended_locally() -> Result<()> {
    let mut app = app()?;
    let note = app.run(|| Note::insert(new_note("x")))?;

    let shared = app.run(|| note.resource().register());

    assert_eq!(shared.err().map(|e| e.kind().status()), Some(503));
    assert_eq!(note.resource().owner(), "acloud");
    Ok(())
}
