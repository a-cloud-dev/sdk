use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::json;
use acloud::testing::TestApp;
use plugin_crate as _;

#[test]
fn a_created_note_is_listed() -> acloud::Result<()> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;

    let created = app.post("/notes", &json!({ "title": "Milk" }));
    let listed = app.get("/notes").json()?;

    assert_eq!(created.status, 200);
    assert_eq!(listed[0]["title"], "Milk");
    Ok(())
}

#[test]
fn the_page_lists_a_note_sent_by_its_form() -> acloud::Result<()> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;

    let sent = app.visit(Method::Post, "/", &json!({ "title": "Milk" }));
    let shown = app.visit(Method::Get, "/", &json!({}));

    assert_eq!(sent, Answer::Redirect("/".to_owned()));
    assert!(matches!(shown, Answer::Page(screen) if screen.props.contains("Milk")));
    Ok(())
}

#[test]
fn a_note_is_ticked_off_from_the_page() -> acloud::Result<()> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    app.visit(Method::Post, "/", &json!({ "title": "Milk" }));

    app.visit(Method::Post, "/1/done", &json!({}));

    assert_eq!(app.get("/notes").json()?[0]["done"], true);
    Ok(())
}
