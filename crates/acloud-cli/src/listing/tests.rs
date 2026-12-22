use std::path::PathBuf;

use super::*;

const GOOD: &str = r#"
category = "productivity"
icon = "assets/icon.svg"

[names]
en = "Notes"

[summaries]
en = "Keep short notes."

[descriptions]
en = "Write something down and find it again."

[[changelog]]
version = "0.1.0"
date = "2026-01-31"
[changelog.entries]
en = ["First version."]
"#;

const ICON: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
<rect width="64" height="64" fill="#345"/></svg>"##;

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    bytes.extend(width.to_be_bytes());
    bytes.extend(height.to_be_bytes());
    bytes.extend([8, 6, 0, 0, 0, 0, 0, 0, 0]);
    bytes
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> std::io::Result<Self> {
        let root =
            std::env::temp_dir().join(format!("acloud-listing-{}-{name}", std::process::id()));
        std::fs::create_dir_all(root.join("assets"))?;
        std::fs::write(root.join("assets/icon.svg"), ICON)?;
        Ok(Self(root))
    }

    fn problem(&self, listing: &str) -> String {
        let project = Project {
            root: self.0.clone(),
            name: "notes".to_owned(),
            version: "0.1.0".to_owned(),
        };
        if std::fs::write(self.0.join(FILE), listing).is_err() {
            return "not written".to_owned();
        }
        load(&project).map_or_else(|failure| failure.to_string(), |_| String::new())
    }

    fn put(&self, file: &str, bytes: &[u8]) -> std::io::Result<()> {
        std::fs::write(self.0.join(file), bytes)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn with_screenshot(file: &str, alt: &str) -> String {
    format!("{GOOD}\n[[screenshots]]\nfile = \"{file}\"\n[screenshots.alt]\n{alt}\n")
}

fn assert_says(found: &str, expected: &str) {
    assert!(found.contains(expected), "{expected:?} not in {found:?}");
}

#[test]
fn a_complete_listing_is_accepted() -> std::io::Result<()> {
    let folder = Folder::new("good")?;
    folder.put("assets/list.png", &png(1280, 720))?;

    assert_eq!(folder.problem(GOOD), "");
    let with_picture = with_screenshot("assets/list.png", "en = \"The list\"");
    assert_eq!(folder.problem(&with_picture), "");
    Ok(())
}

#[test]
fn missing_texts_are_named() -> std::io::Result<()> {
    let folder = Folder::new("texts")?;
    let german = GOOD.replace("en = \"Notes\"", "en = \"Notes\"\nde = \"Notizen\"");

    assert_says(&folder.problem(&german), "summaries.de");
    let empty = GOOD.replace("Keep short notes.", " ");
    assert_says(&folder.problem(&empty), "summaries.en");
    let old = GOOD.replace("version = \"0.1.0\"", "version = \"0.0.9\"");
    assert_says(&folder.problem(&old), "version 0.1.0");
    let long = GOOD.replace("Keep short notes.", &"a".repeat(121));
    assert_says(&folder.problem(&long), "120");
    let date = GOOD.replace("2026-01-31", "31.01.2026");
    assert_says(&folder.problem(&date), "date");
    let extra = format!("official = true\n{GOOD}");
    assert_says(&folder.problem(&extra), "official");
    Ok(())
}

#[test]
fn files_are_checked_for_place_type_size_and_dimensions() -> std::io::Result<()> {
    let folder = Folder::new("files")?;
    folder.put("assets/small.png", &png(100, 100))?;
    folder.put("assets/not.png", b"hello")?;
    folder.put("assets/big.png", &vec![0; 1100 * 1024])?;
    let alt = "en = \"x\"";
    let shot = |file: &str| folder.problem(&with_screenshot(file, alt));

    assert_says(&shot("assets/none.png"), "does not exist");
    assert_says(&shot("https://example.org/a.png"), "assets folder");
    assert_says(&shot("assets/../Cargo.toml"), "assets folder");
    assert_says(&shot("assets/small.png"), "100x100");
    assert_says(&shot("assets/not.png"), "damaged");
    assert_says(&shot("assets/big.png"), "1024 KiB");
    assert_says(&shot("assets/icon.svg"), ".png or .webp");
    let video = GOOD.replace("category", "video = \"assets/not.png\"\ncategory");
    assert_says(&folder.problem(&video), ".mp4");
    Ok(())
}

#[test]
fn an_icon_must_be_square_and_self_contained() -> std::io::Result<()> {
    let folder = Folder::new("icon")?;
    let cases = [
        (ICON.replace("0 0 64 64", "0 0 64 32"), "square"),
        (ICON.replace("<rect", "<script>a()</script><rect"), "script"),
        (ICON.replace("<rect", "<rect onload=\"a()\""), "script"),
        (
            ICON.replace("<rect", "<image href=\"https://x.org/a.png\"/><rect"),
            "elsewhere",
        ),
        (ICON.replace("#345", "url(https://x.org/a)"), "elsewhere"),
    ];

    for (icon, expected) in cases {
        folder.put("assets/icon.svg", icon.as_bytes())?;
        assert_says(&folder.problem(GOOD), expected);
    }
    Ok(())
}

#[test]
fn the_example_of_the_guide_is_accepted() -> std::io::Result<()> {
    let guide = include_str!("../../../../guide/listing.md");
    let example = guide
        .split_once("```toml\n")
        .and_then(|(_, rest)| rest.split_once("```"))
        .map_or("", |(block, _)| block);
    let folder = Folder::new("guide")?;
    folder.put("assets/list.png", &png(1280, 720))?;
    folder.put("assets/demo.mp4", b"\0\0\0\x18ftypisom")?;

    assert_eq!(folder.problem(example), "");
    Ok(())
}
