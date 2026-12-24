//! An event declared by one plugin and heard by another, from `acloud-plugin new` on.

mod common;

use std::path::Path;

use common::{TestResult, Workshop};

const PROJECTS: &str = include_str!("guests/projects.rs");
const LISTENER: &str = include_str!("guests/listener.rs");
const ADDRESS: &str = "https://plugins.example.com/";

fn contains_all(text: &str, wanted: &[&str]) {
    for part in wanted {
        assert!(text.contains(part), "{part}: {text}");
    }
}

fn publisher_says_what_it_publishes(workshop: &Workshop) -> TestResult {
    workshop.plugin("projects", PROJECTS)?;
    workshop.succeed("projects", &["migrate"]);
    workshop.succeed("projects", &["package"]);
    let manifest = workshop.file("projects/target/acloud/manifest.toml")?;
    contains_all(
        &manifest,
        &[
            "[[events]]",
            r#"name = "item-changed""#,
            r#"subject = "item""#,
            "[events.text]",
            r#"en = "A work item was created or changed.""#,
            r#"de = "Eine Aufgabe wurde angelegt oder geändert.""#,
        ],
    );
    assert!(workshop.file("projects/released/events.toml").is_ok());
    Ok(())
}

fn listener_needs_no_function_and_no_install(workshop: &Workshop) -> TestResult {
    let folder = workshop.plugin("notes", LISTENER)?;
    let added = workshop.succeed("notes", &["add", "projects"]);
    assert!(added.contains("ITEM_CHANGED"), "{added}");
    let written = workshop.file("notes/src/projects.rs")?;
    contains_all(
        &written,
        &[
            "/// A work item was created or changed.",
            "pub const ITEM_CHANGED",
        ],
    );

    workshop.succeed("notes", &["check"]);

    let manifest = workshop.file("notes/target/acloud/manifest.toml")?;
    contains_all(
        &manifest,
        &[
            r#"listens = ["projects"]"#,
            r#"name = "item-changed""#,
            r#"name = "person.removed""#,
            r#"name = "collection.changed""#,
            r#"name = "file.changed""#,
            r#"name = "file.removed""#,
            r#"name = "folder.withdrawn""#,
            r#"name = "mail.changed""#,
            r#"name = "chat.changed""#,
        ],
    );
    assert!(!manifest.contains("optional"), "{manifest}");
    assert!(!folder.join("deps/projects.wit").exists());
    Ok(())
}

fn a_wrong_name_does_not_build(workshop: &Workshop, folder: &Path) -> TestResult {
    let library = folder.join("src/lib.rs");
    let right = std::fs::read_to_string(&library)?;
    std::fs::write(
        &library,
        right.replace("projects::ITEM_CHANGED", "projects::ITEM_CHANGD"),
    )?;
    let refused = workshop.refuse("notes", &["build"]);
    assert!(refused.contains("ITEM_CHANGD"), "{refused}");
    std::fs::write(&library, &right)?;

    let module = folder.join("src/projects.rs");
    let written = std::fs::read_to_string(&module)?;
    std::fs::write(
        &module,
        written.replace("\"item-changed\"", "\"item-gone\""),
    )?;
    let refused = workshop.refuse("notes", &["build"]);
    assert!(refused.contains("does not publish"), "{refused}");
    std::fs::write(&module, written)?;
    Ok(())
}

fn the_store_lists_events(workshop: &Workshop) -> TestResult {
    workshop.succeed("", &["keys"]);
    workshop.succeed(
        "projects",
        &["publish", "--to", "../shelf", "--url", ADDRESS],
    );
    let index: serde_json::Value = serde_json::from_str(&workshop.file("shelf/index.json")?)?;
    let events = &index["packages"][0]["events"];
    assert_eq!(events[0]["name"], "item-changed", "{index}");
    assert_eq!(
        events[0]["text"]["en"],
        "A work item was created or changed."
    );
    assert!(workshop.file("shelf/projects/0.1.0/events.toml").is_ok());
    Ok(())
}

fn a_removed_event_needs_a_new_major_version(workshop: &Workshop, folder: &Path) -> TestResult {
    let library = folder.join("src/lib.rs");
    let renamed = PROJECTS.replace("ITEM_CHANGED", "ITEM_SAVED");
    std::fs::write(library, renamed)?;
    let refused = workshop.refuse("projects", &["check"]);
    contains_all(&refused, &["item-changed was removed", "0.2.0"]);

    let cargo = folder.join("Cargo.toml");
    let text = std::fs::read_to_string(&cargo)?;
    std::fs::write(
        cargo,
        text.replace("version = \"0.1.0\"", "version = \"1.0.0\""),
    )?;
    let listing = folder.join("listing.toml");
    let text = std::fs::read_to_string(&listing)?;
    std::fs::write(listing, text.replace("0.1.0", "1.0.0"))?;
    workshop.succeed("projects", &["check"]);
    Ok(())
}

#[test]
fn an_event_is_declared_once_and_heard_by_name() -> TestResult {
    let workshop = Workshop::new("events")?;
    publisher_says_what_it_publishes(&workshop)?;
    listener_needs_no_function_and_no_install(&workshop)?;
    a_wrong_name_does_not_build(&workshop, &workshop.root.join("notes"))?;
    the_store_lists_events(&workshop)?;
    a_removed_event_needs_a_new_major_version(&workshop, &workshop.root.join("projects"))
}
