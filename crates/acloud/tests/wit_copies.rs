//! The interfaces in `wit/` are copies of those of a.cloud. Run it with
//! `ACLOUD_SOURCE=<checkout of a.cloud> cargo test -p acloud --test wit_copies -- --ignored`.

use std::error::Error;
use std::path::{Path, PathBuf};

const COPIES: [(&str, &str); 6] = [
    ("platform", "crates/platform/wit"),
    ("http", "crates/api/wit/acloud-http"),
    ("serve", "crates/api/wit/acloud-serve"),
    ("service", "crates/runtime/wit"),
    ("page", "docs/platform-2/interfaces"),
    ("shell", "docs/platform-2/interfaces"),
];
/// Where an interface is written down that the cloud does not build yet.
const DRAFTS: &str = "docs/platform-2/interfaces";

fn differences(cloud: &Path, ours: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut different = Vec::new();
    for (folder, theirs) in COPIES {
        let Ok(entries) = std::fs::read_dir(ours.join(folder)) else {
            continue;
        };
        for entry in entries {
            let path = entry?.path();
            let name = path.file_name().ok_or("a file without a name")?;
            let mut source = cloud.join(theirs).join(name);
            if !source.exists() {
                source = cloud.join(DRAFTS).join(name);
            }
            if std::fs::read_to_string(&source).ok() != Some(std::fs::read_to_string(&path)?) {
                different.push(path.display().to_string());
            }
        }
    }
    different.extend(only_in_the_cloud(cloud, ours)?);
    Ok(different)
}

fn only_in_the_cloud(cloud: &Path, ours: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut theirs: Vec<PathBuf> = ["crates/platform/wit", "crates/runtime/wit"]
        .map(|folder| cloud.join(folder))
        .into();
    for package in std::fs::read_dir(cloud.join("crates/api/wit"))? {
        theirs.push(package?.path());
    }
    let mut alone = Vec::new();
    for source in theirs {
        let copy = COPIES.iter().find(|(_, path)| cloud.join(path) == source);
        for entry in std::fs::read_dir(&source)? {
            let path = entry?.path();
            let name = path.file_name().ok_or("a file without a name")?;
            if !copy.is_some_and(|(folder, _)| ours.join(folder).join(name).exists()) {
                alone.push(path.display().to_string());
            }
        }
    }
    Ok(alone)
}

#[test]
#[ignore = "needs a checkout of a.cloud in ACLOUD_SOURCE"]
fn the_interfaces_are_the_same_text_as_those_of_the_cloud() -> Result<(), Box<dyn Error>> {
    let cloud = std::env::var("ACLOUD_SOURCE")?;
    let ours = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../wit");
    let different = differences(Path::new(&cloud), &ours)?;
    assert!(
        different.is_empty(),
        "not the text of a.cloud: {different:#?}"
    );
    Ok(())
}

#[test]
fn an_interface_that_only_the_cloud_has_is_named() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("only-the-cloud");
    for file in [
        "cloud/crates/platform/wit/both.wit",
        "cloud/crates/platform/wit/new-there.wit",
        "cloud/crates/api/wit/acloud-new/handler.wit",
        "cloud/crates/runtime/wit/service.wit",
        "ours/platform/both.wit",
        "ours/service/service.wit",
    ] {
        let path = root.join(file);
        std::fs::create_dir_all(path.parent().ok_or("a file without a folder")?)?;
        std::fs::write(path, "package acloud:test;")?;
    }

    let different = differences(&root.join("cloud"), &root.join("ours"))?;

    assert_eq!(different.len(), 2, "{different:#?}");
    for name in ["new-there.wit", "acloud-new"] {
        assert!(different.iter().any(|line| line.contains(name)), "{name}");
    }
    Ok(())
}
