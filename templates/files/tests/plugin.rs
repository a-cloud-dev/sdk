use acloud::http::Method;
use acloud::pages::{Answer, FileSource};
use acloud::serde_json::json;
use acloud::testing::TestApp;
use plugin_crate as _;

#[test]
fn an_attached_file_is_kept_until_its_document_is_removed() -> acloud::Result<()> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    let file = app.stand_ins().attach("plan.txt", "text/plain", b"plan");

    let added = app.visit(Method::Post, "/", &json!({ "title": "Plan" }));
    let shown = app.visit(Method::Get, "/1", &json!({}));

    assert_eq!(added, Answer::Redirect("/".to_owned()));
    assert!(
        matches!(shown, Answer::Page(screen) if screen.files[0].source == FileSource::Blob(file.id.clone()))
    );
    assert!(app.stand_ins().blob(&file.id).is_some_and(|(_, kept)| kept));

    app.visit(Method::Delete, "/1", &json!({}));

    assert!(
        app.stand_ins()
            .blob(&file.id)
            .is_some_and(|(_, kept)| !kept)
    );
    Ok(())
}

#[test]
fn a_document_without_a_file_is_refused() -> acloud::Result<()> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;

    let answer = app.visit(Method::Post, "/", &json!({ "title": "Plan" }));

    assert!(matches!(answer, Answer::Invalid(_)));
    Ok(())
}
