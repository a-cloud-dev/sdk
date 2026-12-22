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
