#![cfg(feature = "testing")]
//! A handler hears which properties the page asks for.

use std::path::Path;

use acloud::Result;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::TestApp;

#[acloud::pages]
mod screens {
    use acloud::pages::{Answer, show, wants};
    use acloud::prelude::*;

    #[acloud::view]
    pub struct Found {
        hits: Vec<String>,
        read: Vec<String>,
    }

    #[get("/", read_only)]
    fn find() -> Result<Answer> {
        let read = ["hits", "labels"].into_iter().filter(|name| wants(name));
        show(&Found {
            hits: vec!["Plan".to_owned()],
            read: read.map(str::to_owned).collect(),
        })
    }
}

fn props(answer: Answer) -> Value {
    let Answer::Page(screen) = answer else {
        panic!("a page answers");
    };
    match from_str(&screen.props) {
        Ok(props) => props,
        Err(error) => panic!("the page is no JSON: {error}"),
    }
}

#[test]
fn a_handler_hears_what_a_partial_visit_asks_for() -> Result<()> {
    let mut app = TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))?;

    let whole = json!({"hits": ["Plan"], "read": ["hits", "labels"]});
    assert_eq!(props(app.visit(Method::Get, "/", &json!({}))), whole);
    let part = props(app.visit_only("/", &["hits", "read"]));
    assert_eq!(part, json!({"hits": ["Plan"], "read": ["hits"]}));
    assert_eq!(props(app.visit_only("/", &["read"])), json!({"read": []}));
    assert_eq!(props(app.visit(Method::Get, "/", &json!({}))), whole);
    Ok(())
}
