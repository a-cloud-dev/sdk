use std::error::Error;
use std::path::{Path, PathBuf};

use acloud_conformance::wit::differences;

fn folder(name: &str, text: &str) -> Result<PathBuf, Box<dyn Error>> {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join("log.wit"), text)?;
    Ok(folder)
}

const SDK: &str = "package acloud:platform@1.0.0;
interface log { record line { text: string } write: func(line: line); }";

#[test]
fn layout_and_comments_do_not_count() -> Result<(), Box<dyn Error>> {
    let sdk = folder("same-sdk", SDK)?;
    let platform = folder(
        "same-platform",
        "package acloud:platform@1.0.0;\n// a note\ninterface log {\n write: func(line: line);\n record line { text: string }\n}",
    )?;

    assert_eq!(differences(&sdk, &platform)?, Vec::<String>::new());
    Ok(())
}

#[test]
fn missing_changed_and_extra_items_are_named() -> Result<(), Box<dyn Error>> {
    let sdk = folder("other-sdk", SDK)?;
    let platform = folder(
        "other-platform",
        "package acloud:platform@1.0.0;
         interface log { record line { text: string, level: u8 } flush: func(); }",
    )?;

    let found = differences(&sdk, &platform)?.join("\n");

    assert!(found.contains("log.flush is missing in the SDK"), "{found}");
    assert!(found.contains("log.line differs"), "{found}");
    assert!(
        found.contains("log.write is not in the platform"),
        "{found}"
    );
    Ok(())
}
