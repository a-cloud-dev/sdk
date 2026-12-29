//! `[[begins]]` of `plugin.toml` is checked and stands in the package.

mod common;

use common::{TestResult, Workshop};

const SECTION: &str = r#"
[[begins]]
what = "event"
icon = "calendar"
path = "/?new=1"
names = { en = "Create event" }
takes = { title = "line", files = "files" }
"#;

#[test]
fn what_can_begin_in_a_plugin_stands_in_its_package() -> TestResult {
    let workshop = Workshop::new("begins")?;
    workshop.succeed("", &["new", "dates"]);
    let sections = workshop.root.join("dates/plugin.toml");
    let before = std::fs::read_to_string(&sections).unwrap_or_default();
    let write = |text: &str| std::fs::write(&sections, format!("{before}{text}"));

    write(&SECTION.replace("\"line\"", "\"moment\""))?;
    let refused = workshop.refuse("dates", &["check"]);
    assert!(refused.contains("[[begins]] `event`"), "{refused}");

    write(SECTION)?;
    let refused = workshop.refuse("dates", &["check"]);
    assert!(refused.contains("acloud::files"), "{refused}");

    write(&SECTION.replace("\"files\"", "\"copies\""))?;
    workshop.succeed("dates", &["check"]);
    let manifest = workshop.file("dates/target/acloud/manifest.toml")?;
    assert!(manifest.contains("[[begins]]"), "{manifest}");
    assert!(manifest.contains("files = \"copies\""), "{manifest}");
    Ok(())
}
