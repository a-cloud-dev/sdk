//! The version of a.cloud that packages ask for grows with what this SDK offers.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const LEVEL: &str = "141";
const INTERFACES: &str = "a01e8ac895257e5f312d26e64391170084d0a0a909802c9ea7c5f183ea6a791d";

fn files(folder: &Path, found: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            files(&path, found)?;
        } else {
            found.push(path);
        }
    }
    found.sort();
    Ok(())
}

#[test]
fn a_new_interface_or_kit_level_asks_for_the_a_cloud_that_has_it() -> std::io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let level = std::fs::read_to_string(root.join("ui/src/level.ts"))?;
    let mut all = Vec::new();
    files(&root.join("wit"), &mut all)?;
    let mut text = String::new();
    for file in all {
        let _ = write!(text, "{}", std::fs::read_to_string(file)?.replace('\r', ""));
    }
    let hint = "The interfaces in wit/ or UI_LEVEL changed. Do three things together: \
        1. If the last released a.cloud lacks the change, set MIN_ACLOUD in \
        crates/acloud-cli/src/manifest.rs to the next a.cloud version, or name a \
        new function under NEWER there if only its callers need it. \
        2. Set OFFERS in crates/plugins of a.cloud to the same version and merge both \
        at once, or the server of `acloud-plugin dev` refuses every new app. \
        3. Write the new level and digest into this test.";

    assert!(level.contains(&format!("UI_LEVEL = {LEVEL}\n")), "{hint}");
    assert_eq!(
        acloud_cli::keys::sha256(text.as_bytes()),
        INTERFACES,
        "{hint}"
    );
    Ok(())
}
