//! A package that one computer builds and another one signs and publishes.

mod common;

use common::{TestResult, Workshop};
use serde_json::Value;

const PLACE: &str = "https://example.test/releases";
const FIRST: &str = "notes-0.1.0.acpkg";
const SECOND: &str = "notes-0.2.0.acpkg";

fn built(workshop: &Workshop, name: &str) -> TestResult {
    workshop.succeed("notes", &["package"]);
    let made = workshop.root.join("notes/target/acloud").join(name);
    std::fs::copy(made, workshop.root.join(name))?;
    Ok(())
}

fn publish(package: &str, before: &[&str]) -> Vec<String> {
    let name = package.rsplit('/').next().unwrap_or(package);
    let at = format!("{PLACE}/{name}");
    let mut asked = vec![
        "publish",
        "--package",
        package,
        "--to",
        "shelf",
        "--at",
        &at,
    ];
    asked.extend(before.iter().flat_map(|one| ["--before", one]));
    asked.into_iter().map(str::to_owned).collect()
}

fn words(asked: &[String]) -> Vec<&str> {
    asked.iter().map(String::as_str).collect()
}

fn change(workshop: &Workshop, file: &str, from: &str, to: &str) -> TestResult {
    let path = workshop.root.join("notes").join(file);
    let text = std::fs::read_to_string(&path)?;
    assert!(text.contains(from), "{file}: {from}");
    std::fs::write(&path, text.replacen(from, to, 1))?;
    Ok(())
}

fn repacked(package: &[u8], change: impl Fn(&str, Vec<u8>) -> Vec<u8>) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let unpacked = zstd::decode_all(package)?;
    let mut archive = tar::Builder::new(Vec::new());
    for entry in tar::Archive::new(unpacked.as_slice()).entries()? {
        let mut entry = entry?;
        let path = entry.path()?.display().to_string();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        let bytes = change(&path, bytes);
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        archive.append_data(&mut header, path, bytes.as_slice())?;
    }
    zstd::encode_all(archive.into_inner()?.as_slice(), 3)
}

fn with_manifest(package: &[u8], from: &str, to: &str) -> std::io::Result<Vec<u8>> {
    repacked(package, |path, bytes| {
        if path != "manifest.toml" {
            return bytes;
        }
        String::from_utf8_lossy(&bytes)
            .replacen(from, to, 1)
            .into_bytes()
    })
}

fn it_is_reviewed(workshop: &Workshop) -> TestResult {
    let bytes = std::fs::read(workshop.root.join(FIRST))?;

    let text = workshop.succeed("", &["review", FIRST]);

    assert!(
        text.contains("| notes | – | 0.1.0 | ") && text.contains(" (first version) |"),
        "{text}"
    );
    assert!(
        text.contains("- **Rights:** ") && text.contains("`sql`"),
        "{text}"
    );
    assert!(text.contains(&acloud_cli::keys::sha256(&bytes)), "{text}");
    Ok(())
}

fn a_changed_one_is_refused(workshop: &Workshop) -> TestResult {
    let whole = std::fs::read(workshop.root.join(FIRST))?;
    let cases = [
        ("version = \"0.1.0\"", "version = \"0.1.1\"", "notes-0.1.1"),
        ("id = \"notes\"", "id = \"../notes\"", "name"),
        (
            "\"acloud:platform/sql\"",
            "\"acloud:platform/live\"",
            "live",
        ),
        ("[capabilities]", "[capabilities]\nshell = true", "shell"),
    ];
    std::fs::create_dir_all(workshop.root.join("changed"))?;
    let place = format!("changed/{FIRST}");
    let asked = publish(&place, &[]);
    for (from, to, expected) in cases {
        std::fs::write(workshop.root.join(&place), with_manifest(&whole, from, to)?)?;
        for asked in [vec!["review", place.as_str()], words(&asked)] {
            let why = workshop.refuse("", &asked);
            assert!(why.contains(expected), "{to}: {why}");
        }
    }
    std::fs::write(workshop.root.join(&place), &whole[..whole.len() / 2])?;
    workshop.refuse("", &words(&asked));
    assert!(!workshop.root.join("shelf").exists());
    Ok(())
}

fn entry(workshop: &Workshop, folder: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let index: Value = serde_json::from_str(&workshop.file(&format!("{folder}/index.json"))?)?;
    Ok(index["packages"][0].clone())
}

fn only_what_the_store_shows_is_kept(workshop: &Workshop) -> TestResult {
    let first = publish(FIRST, &[]);
    let unsigned = workshop.refuse("", &words(&first));
    assert!(unsigned.contains("acloud-plugin keys"), "{unsigned}");
    workshop.succeed("", &["keys"]);
    workshop.succeed("", &words(&first));
    workshop.succeed(
        "notes",
        &[
            "publish",
            "--to",
            "../twin",
            "--url",
            "https://twin.example.test",
        ],
    );

    let mut twin = entry(workshop, "twin")?;
    twin["downloadUrl"] = format!("{PLACE}/{FIRST}").into();
    assert_eq!(entry(workshop, "shelf")?, twin);
    assert_eq!(twin["author"], "Ada Example");
    assert!(twin["minAcloud"].is_string());
    let place = workshop.root.join("shelf/notes/0.1.0");
    assert!(place.join("assets/icon.svg").is_file());
    assert!(!place.join(FIRST).exists());
    Ok(())
}

fn a_published_version_stays(workshop: &Workshop) -> TestResult {
    let whole = std::fs::read(workshop.root.join(FIRST))?;
    let index = workshop.file("shelf/index.json")?;
    let other = with_manifest(&whole, "category = \"", "category = \"other-")?;
    std::fs::write(workshop.root.join("changed").join(FIRST), other)?;

    let twice = workshop.refuse("", &words(&publish(&format!("changed/{FIRST}"), &[])));

    assert!(twice.contains("already published"), "{twice}");
    assert_eq!(workshop.file("shelf/index.json")?, index);
    Ok(())
}

fn a_new_version_is_compared(workshop: &Workshop) -> TestResult {
    change(workshop, "Cargo.toml", "\"0.1.0\"", "\"0.2.0\"")?;
    change(workshop, "listing.toml", "\"0.1.0\"", "\"0.2.0\"")?;
    let plugin = workshop.root.join("notes/plugin.toml");
    let declared = std::fs::read_to_string(&plugin).unwrap_or_default();
    let host = "[fetch]\nhosts = [\"new.example.test\"]";
    std::fs::write(plugin, format!("{declared}\n{host}\n"))?;
    let asks =
        "acloud::fetch::get(\"https://new.example.test/\").send()?;\n        Note::insert(input)?;";
    change(workshop, "src/lib.rs", "Note::insert(input)?;", asks)?;
    built(workshop, SECOND)?;

    let text = workshop.succeed("", &["review", SECOND, "--before", FIRST]);
    let (_, new) = text
        .split_once("more than before:**")
        .ok_or("nothing new")?;
    let (new, _) = new.split_once("<details>").ok_or("no end")?;
    assert!(new.contains("`new.example.test`"), "{text}");
    assert!(!new.contains("`sql`"), "{text}");

    let alone = workshop.refuse("", &words(&publish(SECOND, &[])));
    assert!(alone.contains("--before"), "{alone}");
    let wrong = format!("changed/{FIRST}");
    let wrong = workshop.refuse("", &words(&publish(SECOND, &[&wrong])));
    assert!(wrong.contains("--before"), "{wrong}");
    workshop.succeed("", &words(&publish(SECOND, &[FIRST])));
    assert_eq!(entry(workshop, "shelf")?["version"], "0.2.0");
    assert!(!workshop.root.join("shelf/notes/0.1.0").exists());
    assert!(
        workshop
            .root
            .join("shelf/notes/0.2.0/assets/icon.svg")
            .is_file()
    );

    let older = workshop.refuse("", &words(&publish(FIRST, &[SECOND])));
    assert!(older.contains("older than the published 0.2.0"), "{older}");
    Ok(())
}

#[test]
fn a_finished_package_is_checked_and_published_without_its_plugin() -> TestResult {
    let workshop = Workshop::new("elsewhere")?;
    workshop.succeed("", &["new", "notes"]);
    let named = "[package]\nauthors = [\"Ada Example <ada@example.test>\"]";
    change(&workshop, "Cargo.toml", "[package]", named)?;
    built(&workshop, FIRST)?;

    it_is_reviewed(&workshop)?;
    a_changed_one_is_refused(&workshop)?;
    only_what_the_store_shows_is_kept(&workshop)?;
    a_published_version_stays(&workshop)?;
    a_new_version_is_compared(&workshop)
}
