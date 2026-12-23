#![cfg(feature = "testing")]
//! Page handlers spread over several modules answer as one.

use std::path::Path;

use acloud::Result;
use acloud::http::Method;
use acloud::pages::{Answer, redirect};
use acloud::serde_json::json;
use acloud::testing::TestApp;

#[path = "page_parts_files/people.rs"]
mod people;

#[acloud::pages(with = [notes, crate::settings, crate::archive::screens, people::routes])]
mod screens {
    use acloud::pages::{Answer, redirect};
    use acloud::prelude::*;

    #[get("/{name}", read_only)]
    fn any(name: String) -> Result<Answer> {
        Ok(redirect(format!("/main/{name}")))
    }
}

#[acloud::pages(part)]
mod notes {
    use acloud::pages::{Answer, redirect};
    use acloud::prelude::*;

    #[get("/notes", read_only)]
    fn list() -> Result<Answer> {
        Ok(redirect("/part/notes"))
    }
}

#[acloud::pages(part)]
mod settings {
    use acloud::pages::{Answer, redirect};
    use acloud::prelude::*;

    #[post("/settings")]
    fn save() -> Result<Answer> {
        Ok(redirect("/part/settings"))
    }
}

mod archive {
    #[acloud::pages(part)]
    pub mod screens {
        use acloud::pages::{Answer, redirect};
        use acloud::prelude::*;

        #[get("/archive", read_only)]
        fn list() -> Result<Answer> {
            Ok(redirect("/part/archive"))
        }
    }
}

#[test]
fn a_part_inside_another_module_answers_too() -> Result<()> {
    let mut app = TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))?;

    let answer = app.visit(Method::Get, "/archive", &json!({}));

    assert_eq!(answer, redirect("/part/archive"));
    Ok(())
}

#[test]
fn a_part_in_another_file_needs_no_visibility() -> Result<()> {
    let mut app = TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))?;

    let answer = app.visit(Method::Get, "/people", &json!({}));

    assert_eq!(answer, redirect("/part/people"));
    Ok(())
}

#[test]
fn a_fixed_address_in_a_part_wins_over_a_placeholder_elsewhere() -> Result<()> {
    let mut app = TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))?;
    let none = json!({});

    let answers: [Answer; 3] = [
        app.visit(Method::Get, "/notes", &none),
        app.visit(Method::Post, "/settings", &none),
        app.visit(Method::Get, "/other", &none),
    ];

    assert_eq!(answers[0], redirect("/part/notes"));
    assert_eq!(answers[1], redirect("/part/settings"));
    assert_eq!(answers[2], redirect("/main/other"));
    Ok(())
}
