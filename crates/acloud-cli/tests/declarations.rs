//! What code declares and what `plugin.toml` names end up in the manifest.

mod common;

use common::{TestResult, Workshop};

const CONTACTS: &str = include_str!("guests/contacts.rs");
const GUEST: &str = include_str!("guests/declarations.rs");

const PLUGIN_TOML: &str = r#"
[fetch]
hosts = ["api.example.org"]

[secrets]
token = "Token of the other service"

[notifications.done]
en = "{title} is done"
"#;

fn expected() -> [&'static str; 11] {
    [
        r#"http = ["api.example.org"]"#,
        "[[resources]]",
        r#"actions = ["view", "share"]"#,
        "[[subscriptions]]",
        r#"name = "card-changed""#,
        r#"every = "1h""#,
        r#"optional = ["contacts"]"#,
        r#"listens = ["contacts"]"#,
        r#"token = "Token of the other service""#,
        "[notifications.done]",
        r#"en = "{title} is done""#,
    ]
}

#[test]
fn the_manifest_is_derived_from_code_and_plugin_toml() -> TestResult {
    let mut workshop = Workshop::new("declarations")?;
    workshop.plugin("contacts", CONTACTS)?;
    workshop.succeed("contacts", &["migrate"]);
    workshop.succeed("contacts", &["build"]);
    let folder = workshop.plugin("notes", GUEST)?;
    workshop.succeed("notes", &["add", "contacts", "--optional"]);
    let not_yet = workshop.refuse("notes", &["build"]);
    assert!(!not_yet.is_empty());
    workshop.allow_drafts("notes")?;

    let unnamed = workshop.refuse("notes", &["check"]);
    assert!(unnamed.contains("[fetch] hosts"), "{unnamed}");

    std::fs::write(folder.join("plugin.toml"), PLUGIN_TOML)?;
    workshop.succeed("notes", &["check"]);

    let manifest = workshop.file("notes/target/acloud/manifest.toml")?;
    for wanted in expected() {
        assert!(manifest.contains(wanted), "{wanted}: {manifest}");
    }
    for free in ["platform/log", "platform/types", "platform/transactions"] {
        assert!(!manifest.contains(free), "{free}: {manifest}");
    }
    let component = workshop.component("notes")?;
    assert!(acloud_cli::manifest::verify(&manifest, &component, false).is_ok());

    std::fs::create_dir_all(folder.join("migrations"))?;
    std::fs::write(folder.join("migrations/0001_bad.sql"), "DROP SCHEMA other;")?;
    let refused = workshop.refuse("notes", &["check"]);
    assert!(refused.contains("the server would not run"), "{refused}");
    Ok(())
}
