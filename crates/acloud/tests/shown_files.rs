#![cfg(feature = "testing")]
//! What a page shows, the browser has to be able to ask for afterwards.

use std::path::Path;

use acloud::http::Method;
use acloud::pages::{Answer, FileSource};
use acloud::prelude::*;
use acloud::testing::TestApp;

#[acloud::view]
struct Sheet {}

#[acloud::pages]
mod screens {
    use acloud::blobs;
    use acloud::pages::{Answer, Presentation, show};
    use acloud::prelude::*;

    use super::Sheet;

    fn page(id: &str) -> Result<Answer> {
        Ok(show(&Sheet {})?.kept_file("file", id, Presentation::Thumbnail))
    }

    #[get("/kept")]
    fn kept() -> Result<Answer> {
        let drawn = blobs::store("a.png", "image/png", b"png")?;
        drawn.keep()?;
        page(&drawn.id)
    }

    #[get("/forgotten")]
    fn forgotten() -> Result<Answer> {
        page(&blobs::store("a.png", "image/png", b"png")?.id)
    }
}

fn app() -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))
}

#[test]
fn a_kept_blob_is_shown_by_its_id() -> Result<()> {
    let mut app = app()?;

    let shown = app.visit(Method::Get, "/kept", &());

    let Answer::Page(screen) = shown else {
        panic!("{shown:?}");
    };
    assert!(matches!(screen.files[0].source, FileSource::Blob(_)));
    Ok(())
}

#[test]
#[should_panic(expected = "which is not kept")]
fn a_blob_that_is_not_kept_is_not_shown() {
    let Ok(mut app) = app() else {
        return;
    };

    app.visit(Method::Get, "/forgotten", &());
}
