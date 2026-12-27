//! Two plugins from `acloud-plugin new` to a call between their built files.

mod common;

use std::sync::{Arc, Mutex};

use acloud_conformance::{Plugin, Value};
use common::{TestResult, Workshop};

const CONTACTS: &str = include_str!("guests/contacts.rs");
const NOTES: &str = include_str!("guests/notes.rs");

type Linked = Result<(Plugin, Arc<Mutex<Plugin>>), Box<dyn std::error::Error>>;

fn built(workshop: &Workshop) -> TestResult {
    workshop.plugin("contacts", CONTACTS)?;
    workshop.plugin("notes", NOTES)?;
    workshop.succeed("contacts", &["migrate"]);
    workshop.succeed("contacts", &["build"]);
    let added = workshop.run("notes", &["add", "contacts"])?;
    assert!(added.status.success(), "{added:?}");
    said_what_it_wrote(&String::from_utf8_lossy(&added.stdout));
    workshop.succeed("notes", &["migrate"]);
    workshop.succeed("notes", &["build"]);
    Ok(())
}

fn said_what_it_wrote(told: &str) {
    let last: Vec<&str> = told.lines().rev().take(2).collect();
    assert_eq!(
        last,
        [
            "Call it like this: contacts::notify(notes, user)?;",
            "Wrote in src/lib.rs: acloud::app!(contacts);",
        ],
        "{told}"
    );
}

/// The description is read while the plugin is built.
fn a_broken_description_is_named(workshop: &Workshop) -> TestResult {
    let pinned = "notes/deps/contacts.wit";
    let right = workshop.file(pinned)?;
    let line = 1 + right
        .lines()
        .position(|line| line.contains("notify: func"))
        .ok_or("no function")?;
    let wrong = right.replace("notify: func", "notify: fnuc");
    std::fs::write(workshop.root.join(pinned), wrong)?;
    let refused = workshop.refuse("notes", &["build"]);
    assert!(
        refused.contains(&format!("deps/contacts.wit:{line}:")),
        "{refused}"
    );
    assert!(refused.contains("src/lib.rs"), "{refused}");
    std::fs::write(workshop.root.join(pinned), right)?;
    Ok(())
}

fn stored(id: i64, title: &str) -> Vec<Vec<Value>> {
    vec![vec![
        Value::Int64(id),
        Value::Text(title.to_owned()),
        Value::Boolean(false),
    ]]
}

fn linked(workshop: &Workshop) -> Linked {
    let contacts = Arc::new(Mutex::new(Plugin::load(&workshop.component("contacts")?)?));
    let mut notes = Plugin::load(&workshop.component("notes")?)?;
    notes.provide("plugin:contacts/api@1.0.0", &["notify", "echo"], &contacts)?;
    Ok((notes, contacts))
}

fn calls_reach_the_other_plugin(workshop: &Workshop) -> TestResult {
    let (mut notes, contacts) = linked(workshop)?;
    notes.journal.answers.push_back(stored(5, "Milk"));
    let other = |journal_of: &Arc<Mutex<Plugin>>| -> Vec<String> {
        journal_of
            .lock()
            .map(|plugin| plugin.journal.events.clone())
            .unwrap_or_default()
    };
    if let Ok(mut plugin) = contacts.lock() {
        plugin.journal.answers.push_back(vec![vec![
            Value::Int64(1),
            Value::Int64(5),
            Value::Text("7".to_owned()),
        ]]);
    }

    let (answer, _) = notes.request("POST", "/notes", r#"{"title":"Milk"}"#)?;

    assert_eq!(answer.status, 200, "{:?}", notes.journal.events);
    let order: Vec<&str> = notes
        .journal
        .events
        .iter()
        .map(|event| event.split(' ').next().unwrap_or(event))
        .collect();
    assert_eq!(order, ["begin", "INSERT", "commit", "call"]);
    let theirs = other(&contacts);
    assert_eq!(theirs.first().map(String::as_str), Some("begin"));
    assert_eq!(theirs.last().map(String::as_str), Some("commit"));
    Ok(())
}

fn a_call_with_unsaved_changes_is_refused(workshop: &Workshop) -> TestResult {
    let (mut notes, _) = linked(workshop)?;
    notes.journal.answers.push_back(stored(5, "Milk"));

    let (answer, _) = notes.request("POST", "/unsaved", r#"{"title":"Milk"}"#)?;

    assert_eq!(answer.status, 500);
    let events = notes.journal.events.join("\n");
    assert!(events.contains("rollback"), "{events}");
    assert!(events.contains("acloud::db::save()"), "{events}");
    assert!(!events.contains("call notify"), "{events}");
    Ok(())
}

fn refusals_and_values_cross(workshop: &Workshop) -> TestResult {
    let (mut notes, _) = linked(workshop)?;

    let (refused, _) = notes.request("POST", "/refused", "")?;
    let (echoed, _) = notes.request("GET", "/cards/Ada", "")?;

    assert_eq!(refused.status, 422);
    assert_eq!(refused.body, r#"{"error":"nobody to tell"}"#);
    assert_eq!(
        echoed.body,
        r#"[[1,"Ada","Countess",["math"]],[2,"friends","Countess",["math"]]]"#
    );
    Ok(())
}

fn manifest_follows_the_code(workshop: &Workshop) -> TestResult {
    let manifest = workshop.file("notes/target/acloud/manifest.toml")?;
    assert!(
        manifest.contains(r#""acloud:platform/identity""#),
        "{manifest}"
    );
    assert!(manifest.contains(r#""acloud:platform/sql""#), "{manifest}");
    assert!(!manifest.contains("authorization"), "{manifest}");
    assert!(!manifest.contains("routes"), "{manifest}");

    let component = workshop.component("notes")?;
    let edited = manifest.replace(r#""acloud:platform/sql""#, r#""acloud:platform/config""#);
    assert!(acloud_cli::manifest::verify(&manifest, &component, false).is_ok());
    assert!(acloud_cli::manifest::verify(&edited, &component, false).is_err());
    Ok(())
}

fn the_package_holds_what_the_catalog_shows(workshop: &Workshop) -> TestResult {
    let file = workshop
        .root
        .join("contacts/target/acloud/contacts-0.1.0.acpkg");
    let unpacked = zstd::decode_all(std::fs::File::open(file)?)?;
    let mut archive = tar::Archive::new(unpacked.as_slice());
    let names = archive
        .entries()?
        .map(|entry| Ok(entry?.path()?.display().to_string()))
        .collect::<std::io::Result<Vec<_>>>()?;
    for wanted in ["manifest.toml", "component.wasm", "assets/icon.svg"] {
        assert!(names.iter().any(|name| name == wanted), "{names:?}");
    }
    let manifest = workshop.file("contacts/target/acloud/manifest.toml")?;
    assert!(manifest.contains("name = \"Contacts\""), "{manifest}");
    assert!(manifest.contains("[descriptions]"), "{manifest}");
    assert!(manifest.contains("[[changelog]]"), "{manifest}");

    std::fs::remove_file(workshop.root.join("contacts/assets/icon.svg"))?;
    let refused = workshop.refuse("contacts", &["package"]);
    assert!(refused.contains("assets/icon.svg"), "{refused}");
    workshop.succeed("", &["new", "spare"]);
    std::fs::copy(
        workshop.root.join("spare/assets/icon.svg"),
        workshop.root.join("contacts/assets/icon.svg"),
    )?;
    Ok(())
}

fn breaking_the_offered_functions_is_found(workshop: &Workshop) -> TestResult {
    workshop.succeed("contacts", &["package"]);
    assert!(
        workshop
            .file("contacts/released/api.wit")?
            .contains("notify")
    );
    let source = workshop.root.join("contacts/src/lib.rs");

    std::fs::write(&source, CONTACTS.replace("fn echo(", "fn repeat("))?;
    let removed = workshop.refuse("contacts", &["check"]);
    assert!(removed.contains("echo was removed"), "{removed}");
    assert!(removed.contains("2.0.0"), "{removed}");

    let grown = CONTACTS.replace(
        "    pub fn echo(",
        "    pub fn count() -> Result<i64> {\n        Ok(0)\n    }\n\n    pub fn echo(",
    );
    std::fs::write(&source, &grown)?;
    let added = workshop.refuse("contacts", &["check"]);
    assert!(added.contains("1.1.0"), "{added}");

    let raised = grown.replace(
        "#[acloud::export]",
        "#[acloud::export(version = \"1.1.0\")]",
    );
    std::fs::write(&source, raised)?;
    workshop.succeed("contacts", &["check"]);
    Ok(())
}

fn a_bad_name_says_what_to_write(workshop: &Workshop) -> TestResult {
    let unnamed = workshop.refuse("", &["new", "Not A Name"]);
    assert!(unnamed.contains("acloud-plugin new my-notes"), "{unnamed}");
    Ok(())
}

#[test]
fn two_plugins_work_together() -> TestResult {
    let workshop = Workshop::new("flow")?;
    built(&workshop)?;

    a_broken_description_is_named(&workshop)?;
    calls_reach_the_other_plugin(&workshop)?;
    a_call_with_unsaved_changes_is_refused(&workshop)?;
    refusals_and_values_cross(&workshop)?;
    manifest_follows_the_code(&workshop)?;
    breaking_the_offered_functions_is_found(&workshop)?;
    the_package_holds_what_the_catalog_shows(&workshop)?;
    a_bad_name_says_what_to_write(&workshop)
}
