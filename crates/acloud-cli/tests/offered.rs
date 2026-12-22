//! What a function offered to other plugins may look like.

mod common;

use common::{TestResult, Workshop};

const LIBRARY: &str = "mod api;\n";

const API: &str = r#"#[acloud::export]
pub mod api {
    use acloud::prelude::*;

    pub struct Issue {
        pub priority: u8,
        pub marks: Vec<u8>,
    }

    pub fn raise(issue: Issue, by: u8) -> Result<Issue> {
        Ok(Issue {
            priority: issue.priority.saturating_add(by),
            marks: issue.marks,
        })
    }
}
"#;

#[test]
fn small_numbers_cross_and_reserved_names_are_explained() -> TestResult {
    let workshop = Workshop::new("offered")?;
    let folder = workshop.plugin("urgent", LIBRARY)?;
    let api = folder.join("src/api.rs");
    std::fs::write(&api, API)?;
    workshop.succeed("urgent", &["build"]);
    workshop.plugin("asking", "")?;
    workshop.succeed("asking", &["add", "urgent", "--from", "../urgent"]);
    workshop.succeed("asking", &["build"]);

    for (written, told) in [
        ("pub struct Failure { pub at: u8 }", "`Failure` is taken"),
        (
            "pub fn issue() -> Result<()> { Ok(()) }",
            "two things here are called `issue`",
        ),
    ] {
        let more = API.replace(
            "    pub struct Issue",
            &format!("    {written}\n\n    pub struct Issue"),
        );
        std::fs::write(&api, more)?;
        let refused = workshop.refuse("urgent", &["build"]);
        assert!(refused.contains(told), "{refused}");
    }
    Ok(())
}
