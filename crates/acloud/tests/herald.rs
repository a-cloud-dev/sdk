#![cfg(feature = "testing")]
//! The plugin with one of every text, which the cloud installs in its own tests.

use std::path::Path;

use acloud::Result;
use acloud::serde_json::json;
use acloud::testing::TestApp;

#[path = "herald/plugin.rs"]
mod plugin;

#[test]
fn news_is_told_and_counted() -> Result<()> {
    let mut app = TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/herald"))?;

    let told = app.post("/news", &json!({ "title": "lamp" }));

    assert_eq!(told.status, 200);
    assert_eq!(app.tool("count_news", &json!({}))?.text, "1");
    Ok(())
}
