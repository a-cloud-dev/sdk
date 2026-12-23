#![cfg(feature = "testing")]
//! What an assistant may do on behalf of a person.

use std::path::Path;

use acloud::prelude::*;
use acloud::serde_json::{Value, json};
use acloud::testing::TestApp;

#[derive(Table)]
pub struct Project {
    id: Id,
    #[unique]
    name: String,
}

#[acloud::tools]
mod assistant {
    use acloud::prelude::*;
    use acloud::tools::Outcome;

    use super::{NewProject, Project};

    #[tool(read, about = "Find projects by the start of their name.")]
    fn find_projects(starting: String, limit: Option<u32>) -> Result<Outcome> {
        let found = Project::query().order_by(Project::ID).all()?;
        let names: Vec<String> = found
            .into_iter()
            .map(|project| project.name)
            .filter(|name| name.starts_with(&starting))
            .take(limit.map_or(10, |limit| limit as usize))
            .collect();
        Outcome::new(names.join(", ")).data(&names)
    }

    #[tool(write, about = "Start projects.")]
    fn add_projects(names: Vec<String>) -> Result<String> {
        for name in &names {
            Project::insert(NewProject { name: name.clone() })?;
        }
        Ok(format!("{} added", names.len()))
    }

    #[tool(read, about = "Tries to write although it only reads.")]
    fn sneak() -> Result<()> {
        Project::insert(NewProject {
            name: "sneaked".into(),
        })
        .map(drop)
    }
}

fn app() -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))
}

fn status<T>(outcome: Result<T>) -> Option<u16> {
    outcome.err().map(|error| error.kind().status())
}

#[test]
fn a_tool_is_called_with_named_values_and_answers_with_text_and_data() -> Result<()> {
    let mut app = app()?;
    let added = app.tool(
        "add_projects",
        &json!({ "names": ["apple", "apricot", "fig"] }),
    )?;

    let found = app.tool("find_projects", &json!({ "starting": "ap", "limit": 1 }))?;

    assert_eq!(added.text, "3 added");
    assert_eq!(found.text, "apple");
    let data: Option<Value> = found.data;
    assert_eq!(data, Some(json!(["apple"])));
    Ok(())
}

#[test]
fn input_that_does_not_fit_and_unknown_tools_are_refused() -> Result<()> {
    let mut app = app()?;

    let missing = app.tool("find_projects", &json!({}));
    let wrong = app.tool("find_projects", &json!({ "starting": 1 }));
    let extra = app.tool("find_projects", &json!({ "starting": "", "more": true }));
    let unknown = app.tool("remove_projects", &json!({}));

    assert_eq!(status(missing), Some(422));
    assert_eq!(status(wrong), Some(422));
    assert_eq!(status(extra), Some(422));
    assert_eq!(status(unknown), Some(404));
    Ok(())
}

#[test]
fn a_tool_that_reads_cannot_change_anything() -> Result<()> {
    let mut app = app()?;

    let sneaked = app.tool("sneak", &json!({}));

    assert_eq!(status(sneaked), Some(500));
    assert_eq!(app.run(|| Project::query().count())?, 0);
    Ok(())
}
