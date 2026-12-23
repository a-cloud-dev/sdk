#![cfg(all(feature = "testing", feature = "drafts"))]
//! A local test refuses what the server would not know from `plugin.toml` and
//! from the declarations in the code.

use std::path::Path;

use acloud::http::Method;
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::testing::TestApp;
use acloud::{blobs, fetch, secrets};

#[acloud::resource("view", "share")]
struct Folder;

#[acloud::resource("view")]
struct Item;

#[post("/upload")]
fn upload(file: blobs::Blob) -> Result<Response> {
    Ok(Response::blob(file.id, "text/plain"))
}

#[post("/json")]
fn json(input: Json<String>) -> Result<Json<String>> {
    Ok(input)
}

#[acloud::jobs]
mod background {
    #[job(every = "1h")]
    fn remind() -> acloud::Result<()> {
        Ok(())
    }

    #[job(daily = "03:00")]
    fn clean() -> acloud::Result<()> {
        Ok(())
    }
}

fn app() -> Result<TestApp> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/declared");
    TestApp::start(folder)
}

fn problem<T>(outcome: Result<T>) -> String {
    outcome.err().map(|e| format!("{e:?}")).unwrap_or_default()
}

#[test]
fn only_named_things_are_accepted() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().answer("https://", 200, "ok");

    app.run(|| {
        secrets::set("token", "value", "api.example.org")?;
        fetch::get("https://api.example.org/today").send()?;
        Item::item(1).register()?;
        Notification::new("done", Subject::new("item", 1), "/")
            .argument("title", "Milk")
            .send(&["1".to_owned()])?;
        Ok(())
    })?;

    let unnamed = app.run(|| secrets::set("other", "value", "api.example.org"));
    assert!(problem(unnamed).contains("[secrets]"));
    let elsewhere = app.run(|| fetch::get("https://example.com/").send().map(drop));
    assert!(problem(elsewhere).contains("[fetch] hosts"));
    let unfilled = app.run(|| {
        let note = Notification::new("done", Subject::new("item", 1), "/");
        note.send(&["1".to_owned()])
    });
    assert!(problem(unfilled).contains("argument title"));
    let unseen = app.run(|| {
        let note = Notification::new("done", Subject::new("wish", 1), "/");
        note.argument("title", "Milk").send(&["1".to_owned()])
    });
    assert!(problem(unseen).contains("nobody can see `wish`: declare the resource"));
    Ok(())
}

#[test]
fn only_declared_kinds_and_actions_are_shared() -> Result<()> {
    let mut app = app()?;
    let friend = Grantee::User("2".to_owned());

    app.run(|| {
        Folder::item(1).register()?;
        Folder::item(1).share(&friend, &["view"])
    })?;

    let action = app.run(|| Folder::item(1).share(&friend, &["edit"]));
    assert!(problem(action).contains("no action edit"));
    let kind = app.run(|| Resource::new("acloud", "album", 1).register());
    assert!(problem(kind).contains("#[acloud::resource]"));
    Ok(())
}

#[test]
fn a_body_arrives_and_leaves_as_a_blob_up_to_the_limit_of_the_server() -> Result<()> {
    let mut app = app()?;
    let large = vec![b'a'; 256 * 1024];

    let echoed = app.send(Method::Post, "/upload", large.clone());
    let refused = app.send(Method::Post, "/upload", vec![b'a'; 256 * 1024 + 1]);
    let wrong = app.send(Method::Post, "/json", large.clone());

    assert_eq!(echoed.status, 200);
    assert_eq!(echoed.body, large);
    assert_eq!(refused.status, 413);
    assert!(String::from_utf8_lossy(&refused.body).contains("256 KiB"));
    assert_eq!(wrong.status, 422);
    Ok(())
}
