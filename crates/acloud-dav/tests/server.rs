#[path = "notes/plugin.rs"]
mod plugin;

use std::path::Path;

use acloud::http::Response;
use acloud::prelude::*;
use acloud::serve::Served;
use acloud::testing::TestApp;

const HOME: &str = "/remote.php/dav/notes/1/";

fn app() -> TestApp {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/notes"))
        .unwrap_or_else(|error| panic!("{error}"))
}

fn ask(
    app: &mut TestApp,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> Response {
    let served = Served {
        method: method.to_owned(),
        path: path.to_owned(),
        query: String::new(),
        headers: headers
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect(),
        body: body.as_bytes().to_vec(),
        upload: None,
    };
    app.served(served).unwrap_or_else(|error| panic!("{error}"))
}

fn text(response: &Response) -> String {
    String::from_utf8_lossy(&response.body).into_owned()
}

fn header<'a>(response: &'a Response, name: &str) -> &'a str {
    let found = response.headers.iter().find(|(key, _)| key == name);
    found.map_or("", |(_, value)| value.as_str())
}

fn write(app: &mut TestApp, name: &str, body: &str) -> String {
    let answer = ask(app, "PUT", &format!("{HOME}{name}"), &[], body);
    assert_eq!(answer.status, 201, "{}", text(&answer));
    header(&answer, "etag").to_owned()
}

#[test]
fn the_guide_shows_the_server_that_is_tested_here() {
    let guide = include_str!("../../../guide/dav.md");

    assert!(guide.contains(include_str!("notes/plugin.rs").trim_end()));
}

#[test]
fn a_program_writes_reads_lists_and_deletes_notes() {
    let mut app = app();
    let etag = write(&mut app, "a b.txt", "hello");

    let got = ask(&mut app, "GET", &format!("{HOME}a b.txt"), &[], "");
    assert_eq!((got.status, text(&got).as_str()), (200, "hello"));
    assert_eq!(header(&got, "etag"), etag);

    let listed = ask(&mut app, "PROPFIND", HOME, &[("depth", "1")], "");
    assert_eq!(listed.status, 207);
    let listed = text(&listed);
    assert!(
        listed.contains("<d:href>/remote.php/dav/notes/1/a%20b.txt</d:href>"),
        "{listed}"
    );
    assert!(
        listed.contains("<d:getcontentlength>5</d:getcontentlength>"),
        "{listed}"
    );

    let stale = ask(
        &mut app,
        "DELETE",
        &format!("{HOME}a b.txt"),
        &[("if-match", "\"old\"")],
        "",
    );
    assert_eq!(stale.status, 412);
    let gone = ask(
        &mut app,
        "DELETE",
        &format!("{HOME}a b.txt"),
        &[("if-match", &etag)],
        "",
    );
    assert_eq!(gone.status, 204);
}

#[test]
fn a_propfind_of_one_file_tells_what_was_asked_and_what_is_missing() {
    let mut app = app();
    write(&mut app, "one.txt", "x");
    let question = r#"<d:propfind xmlns:d="DAV:" xmlns:o="urn:other"><d:prop><d:getetag/><o:colour/></d:prop></d:propfind>"#;

    let found = ask(
        &mut app,
        "PROPFIND",
        &format!("{HOME}one.txt"),
        &[("depth", "0")],
        question,
    );

    let found = text(&found);
    assert!(found.contains("<d:getetag>\""), "{found}");
    assert!(found.contains("<colour xmlns=\"urn:other\"/>"), "{found}");
    assert!(found.contains("404 Not Found"), "{found}");
}

#[test]
fn another_persons_home_does_not_exist_and_what_cannot_be_written_is_forbidden() {
    let mut app = app();

    let other = ask(
        &mut app,
        "PROPFIND",
        "/remote.php/dav/notes/2/",
        &[("depth", "0")],
        "",
    );
    let deeper = ask(&mut app, "PUT", &format!("{HOME}folder/x.txt"), &[], "x");
    let endless = ask(&mut app, "PROPFIND", HOME, &[], "");

    assert_eq!(other.status, 404);
    assert_eq!(deeper.status, 403);
    assert_eq!(endless.status, 403);
    assert!(text(&endless).contains("<d:propfind-finite-depth/>"));
}

#[test]
fn a_thousand_notes_are_listed_with_one_query() {
    let mut app = app();
    write(&mut app, "n0.txt", "x");
    let one = {
        assert_eq!(
            ask(&mut app, "PROPFIND", HOME, &[("depth", "1")], "").status,
            207
        );
        app.platform_calls()
    };
    app.run(|| {
        for n in 1..1000 {
            plugin::Note::insert(plugin::NewNote {
                person: "1".to_owned(),
                name: format!("m{n}.txt"),
                etag: format!("e{n}"),
                text: "x".to_owned(),
            })?;
        }
        Ok(())
    })
    .unwrap();

    let listed = ask(&mut app, "PROPFIND", HOME, &[("depth", "1")], "");

    assert_eq!(text(&listed).matches("<d:response>").count(), 1001);
    assert_eq!(app.platform_calls(), one);
}
