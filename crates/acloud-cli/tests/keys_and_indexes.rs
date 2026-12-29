//! `acloud-plugin migrate` writes what the row types declare, and no SQL by hand.

mod common;

use common::{TestResult, Workshop};

const SOURCE: &str = r#"use acloud::prelude::*;

#[derive(Table)]
pub struct Project {
    pub id: Id,
    pub name: String,
}

#[derive(Table)]
#[table(unique(project, number), index(project, done))]
pub struct Task {
    pub id: Id,
    #[references(Project, on_delete = cascade)]
    pub project: i64,
    pub number: i32,
    pub done: bool,
}
"#;

#[test]
fn the_migration_has_keys_indexes_and_what_deleting_does() -> TestResult {
    let workshop = Workshop::new("keys")?;
    workshop.plugin("work", SOURCE)?;

    workshop.succeed("work", &["migrate"]);
    let first = workshop.file("work/migrations/0001_initial.sql")?;
    let source = workshop.root.join("work/src/lib.rs");
    std::fs::write(
        &source,
        SOURCE
            .replace(
                "unique(project, number), ",
                "unique(project, done, number), ",
            )
            .replace(", on_delete = cascade", ""),
    )?;
    workshop.succeed("work", &["migrate"]);
    let second = workshop.file("work/migrations/0002_change.sql")?;
    workshop.succeed("work", &["check"]);

    for part in [
        "CONSTRAINT \"task_project_number_key\" UNIQUE (\"tenant\", \"project\", \"number\")",
        "REFERENCES \"project\" (\"tenant\", \"id\") ON DELETE CASCADE",
        "CREATE INDEX \"task_project_done_idx\" ON \"task\" (\"tenant\", \"project\", \"done\")",
    ] {
        assert!(first.contains(part), "{part} is missing in {first}");
    }
    for part in [
        "DROP CONSTRAINT \"task_project_number_key\"",
        "DROP CONSTRAINT \"task_project_fkey\"",
        "ADD CONSTRAINT \"task_project_done_number_key\" UNIQUE",
        "REFERENCES \"project\" (\"tenant\", \"id\");",
    ] {
        assert!(second.contains(part), "{part} is missing in {second}");
    }
    Ok(())
}

#[test]
fn what_the_server_cannot_do_is_refused_while_building() -> TestResult {
    let workshop = Workshop::new("keys-refused")?;
    let folder = workshop.plugin("strict", SOURCE)?;

    for (written, told) in [
        (("on_delete = cascade", "on_delete = set_null"), "cascade"),
        (
            ("unique(project, number)", "unique(project, owner)"),
            "owner",
        ),
    ] {
        std::fs::write(
            folder.join("src/lib.rs"),
            SOURCE.replace(written.0, written.1),
        )?;
        let refused = workshop.refuse("strict", &["build"]);
        assert!(refused.contains(told), "{refused}");
    }
    Ok(())
}

#[test]
fn check_names_a_person_without_a_mark_and_still_passes() -> TestResult {
    let workshop = Workshop::new("people")?;
    let source = SOURCE.replace(
        "pub number: i32,",
        "pub number: i32,\n    pub owner: String,",
    );
    let folder = workshop.plugin("staff", &source)?;
    workshop.succeed("staff", &["migrate"]);

    let warned = workshop.succeed("staff", &["check"]);
    assert!(warned.contains("Warning: task.owner may hold"), "{warned}");

    let marked = source.replace("pub owner", "#[person(goes)]\n    pub owner");
    std::fs::write(folder.join("src/lib.rs"), marked)?;
    let quiet = workshop.succeed("staff", &["check"]);
    assert!(!quiet.contains("Warning"), "{quiet}");
    Ok(())
}
