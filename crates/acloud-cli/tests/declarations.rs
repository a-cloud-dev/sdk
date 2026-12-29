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

fn expected() -> [&'static str; 15] {
    [
        r#""acloud:platform/assistant-tools""#,
        "[[tools]]",
        r#"name = "find_things""#,
        r#"input = "tools/file_things.json""#,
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

fn packed(file: &std::path::Path) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let unpacked = zstd::decode_all(std::fs::File::open(file)?)?;
    let mut archive = tar::Archive::new(unpacked.as_slice());
    let names = archive
        .entries()?
        .map(|entry| Ok(entry?.path()?.display().to_string()))
        .collect::<std::io::Result<Vec<_>>>()?;
    Ok(names)
}

fn asks_for_a_newer_acloud_with_a_newer_function(
    workshop: &Workshop,
    folder: &std::path::Path,
) -> TestResult {
    let code = folder.join("src/lib.rs");
    let before = std::fs::read_to_string(&code)?;
    let mut versions = Vec::new();
    for call in ["secrets::set_for(", "secrets::set_mine("] {
        std::fs::write(&code, before.replace("secrets::set_for(", call))?;
        workshop.succeed("notes", &["build"]);
        let manifest = workshop.file("notes/target/acloud/manifest.toml")?;
        let asked = manifest.lines().find(|line| line.starts_with("min_acloud"));
        versions.push(asked.unwrap_or_default().to_owned());
    }
    std::fs::write(&code, before)?;
    assert_eq!(
        versions,
        [r#"min_acloud = "0.8.2""#, r#"min_acloud = "0.8.3""#]
    );
    Ok(())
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
    let schema = workshop.file("notes/target/acloud/tools/find_things.json")?;
    assert_eq!(
        schema,
        r#"{"additionalProperties":false,"properties":{"most":{"minimum":0,"type":"integer"},"words":{"type":"string"}},"required":["words"],"type":"object"}"#
    );
    let names = workshop.file("notes/target/acloud/tools/file_things.json")?;
    assert!(
        names.contains(r#""items":{"type":"string"},"type":"array""#),
        "{names}"
    );
    let component = workshop.component("notes")?;
    assert!(acloud_cli::manifest::verify(&manifest, &component, false).is_ok());

    workshop.succeed("notes", &["package"]);
    asks_for_a_newer_acloud_with_a_newer_function(&workshop, &folder)?;
    let packed = packed(&workshop.root.join("notes/target/acloud/notes-0.1.0.acpkg"))?;
    for wanted in ["tools/find_things.json", "tools/file_things.json"] {
        assert!(packed.iter().any(|name| name == wanted), "{packed:?}");
    }

    std::fs::create_dir_all(folder.join("migrations"))?;
    std::fs::write(folder.join("migrations/0001_bad.sql"), "DROP SCHEMA other;")?;
    let refused = workshop.refuse("notes", &["check"]);
    assert!(refused.contains("the server would not run"), "{refused}");
    Ok(())
}
