#![cfg(feature = "testing")]
//! Formatted text with pictures, from the element to the column and back.

use acloud::http::Method;
use acloud::pages::{Answer, FileSource, FormattedText};
use acloud::prelude::*;
use acloud::serde_json::{Value, json};
use acloud::testing::TestApp;

#[derive(Table)]
pub struct Sheet {
    id: Id,
    text: Json<FormattedText>,
}

#[acloud::view]
struct Editor {
    text: acloud::pages::Shown,
}

#[data]
struct Sent {
    text: Value,
}

#[acloud::pages]
mod screens {
    use acloud::pages::{Answer, FormattedText, done, show};
    use acloud::prelude::*;

    use super::{Editor, NewSheet, Sent, Sheet};

    #[post("/text")]
    fn save(input: Json<Sent>) -> Result<Answer> {
        match Sheet::query().first()? {
            Some(mut sheet) => {
                sheet.text = Json(sheet.text.edited(input.0.text)?);
                Sheet::update(&sheet)?;
            }
            None => {
                let text = Json(FormattedText::default().edited(input.0.text)?);
                Sheet::insert(NewSheet { text })?;
            }
        }
        Ok(done())
    }

    #[get("/text", read_only)]
    fn open() -> Result<Answer> {
        let sheet = Sheet::query().first()?;
        let text = sheet.map(|sheet| sheet.text.0).unwrap_or_default();
        show(&Editor { text: text.shown() })
    }
}

fn with_pictures(ids: &[&str]) -> Value {
    let pictures: Vec<Value> = ids
        .iter()
        .map(|id| json!({ "type": "image", "attrs": { "src": format!("upload:{id}") } }))
        .collect();
    json!({ "type": "doc", "content": pictures })
}

fn save(app: &mut TestApp, text: Value) -> Answer {
    app.visit(Method::Post, "/text", &json!({ "text": text }))
}

fn open(app: &mut TestApp) -> Result<(Value, Vec<String>)> {
    let Answer::Page(screen) = app.visit(Method::Get, "/text", &json!({})) else {
        panic!("not a page");
    };
    let files = screen
        .files
        .into_iter()
        .filter_map(|file| match file.source {
            FileSource::Blob(id) => Some(id),
            FileSource::File(_) => None,
        })
        .collect();
    Ok((acloud::serde_json::from_str(&screen.props)?, files))
}

fn app() -> Result<TestApp> {
    TestApp::start(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/formatted"))
}

#[test]
fn a_new_picture_is_kept_and_listed_until_it_leaves_the_text() -> Result<()> {
    let mut app = app()?;
    let picture = app.stand_ins().attach("a.png", "image/png", b"png");
    let id = picture.id.clone();

    assert_eq!(save(&mut app, with_pictures(&[&id])), Answer::Done);
    assert_eq!(save(&mut app, with_pictures(&[&id])), Answer::Done);
    let (props, files) = open(&mut app)?;

    assert_eq!(props["text"]["value"], with_pictures(&[&id]));
    assert_eq!(
        props["text"]["images"],
        json!([{ "src": format!("upload:{id}"), "file": id }])
    );
    assert_eq!(files, std::slice::from_ref(&id));
    assert!(app.stand_ins().blob(&id).is_some_and(|(_, kept)| kept));

    assert_eq!(save(&mut app, Value::Null), Answer::Done);
    let (props, files) = open(&mut app)?;
    assert_eq!(props["text"], json!({ "value": null, "images": [] }));
    assert!(files.is_empty());
    assert!(app.stand_ins().blob(&id).is_some_and(|(_, kept)| !kept));
    Ok(())
}

#[test]
fn a_picture_that_was_not_sent_is_refused() -> Result<()> {
    let mut app = app()?;

    let answer = save(&mut app, with_pictures(&["gone"]));

    assert!(matches!(answer, Answer::Invalid(_)), "{answer:?}");
    Ok(())
}
