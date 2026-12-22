//! Changes to what a plugin offers, from the release to the next version.

mod common;

use common::{TestResult, Workshop};

const SOURCE: &str = r#"#[acloud::export]
pub mod api {
    use acloud::prelude::*;

    pub struct Card {
        pub name: String,
    }

    pub fn show(card: Card) -> Result<String> {
        Ok(card.name)
    }
}
"#;

const NEXT: &str = r#"
#[acloud::export(version = "2.0.0")]
pub mod api_next {
    use acloud::prelude::*;

    pub struct Card {
        pub title: String,
    }

    pub fn show(card: Card, loud: bool) -> Result<String> {
        Ok(if loud { card.title.to_uppercase() } else { card.title })
    }
}
"#;

fn source(workshop: &Workshop, text: &str) -> std::io::Result<()> {
    std::fs::write(workshop.root.join("cards/src/lib.rs"), text)
}

fn a_breaking_change_is_named_and_fixed(workshop: &Workshop) -> TestResult {
    source(workshop, &SOURCE.replace("name", "title"))?;

    let refused = workshop.refuse("cards", &["check"]);
    let fixed = workshop.succeed("cards", &["check", "--fix"]);

    assert!(
        refused.contains("the field name was removed from card"),
        "{refused}"
    );
    assert!(refused.contains("acloud-plugin check --fix"), "{refused}");
    assert!(fixed.contains("2.0.0"), "{fixed}");
    let written = workshop.file("cards/src/lib.rs")?;
    assert!(
        written.contains("#[acloud::export(version = \"2.0.0\")]"),
        "{written}"
    );
    Ok(())
}

fn the_old_version_can_stay_beside_the_new_one(workshop: &Workshop) -> TestResult {
    source(workshop, &format!("{SOURCE}{NEXT}"))?;
    let both = workshop.succeed("cards", &["check"]);
    assert!(!both.contains("no longer offered"), "{both}");

    workshop.succeed("cards", &["package"]);
    assert!(workshop.file("cards/released/api.wit")?.contains("@2.0.0"));
    assert!(
        workshop
            .file("cards/released/api-v1.wit")?
            .contains("@1.0.0")
    );

    let only_new = NEXT.to_owned();
    source(workshop, &only_new)?;
    let dropped = workshop.succeed("cards", &["check"]);
    assert!(dropped.contains("1.0.0 is no longer offered"), "{dropped}");
    Ok(())
}

fn a_package_can_be_compared_with(workshop: &Workshop) -> TestResult {
    let package = std::fs::read_dir(workshop.root.join("cards/target/acloud"))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .find(|path| path.extension().is_some_and(|kind| kind == "acpkg"))
        .ok_or("no package")?;
    let package = package.to_string_lossy();
    source(
        workshop,
        &format!(
            "{SOURCE}{}",
            NEXT.replace("loud: bool", "loud: u32")
                .replace("if loud", "if loud > 0")
        ),
    )?;

    let refused = workshop.refuse("cards", &["check", "--against", &package]);

    assert!(
        refused.contains("show.loud changed from bool to u32"),
        "{refused}"
    );
    Ok(())
}

#[test]
fn what_is_offered_changes_over_versions() -> TestResult {
    let workshop = Workshop::new("compatibility")?;
    workshop.plugin("cards", SOURCE)?;
    workshop.succeed("cards", &["package"]);

    a_breaking_change_is_named_and_fixed(&workshop)?;
    the_old_version_can_stay_beside_the_new_one(&workshop)?;
    a_package_can_be_compared_with(&workshop)
}
