//! `acloud-plugin new --files` is a plugin that builds and passes its tests.

mod common;

use common::{TestResult, Workshop};

#[test]
fn a_plugin_with_files_builds_and_passes_its_tests() -> TestResult {
    let workshop = Workshop::new("files-template")?;
    workshop.succeed("", &["new", "papers", "--files"]);

    workshop.succeed("papers", &["test"]);
    workshop.succeed("papers", &["check"]);
    workshop.succeed("papers", &["build", "--quick"]);

    it_opens_and_makes_files(&workshop)
}

fn it_opens_and_makes_files(workshop: &Workshop) -> TestResult {
    let folder = workshop.root.join("papers");
    let source = folder.join("src/lib.rs");
    let code = std::fs::read_to_string(&source)?;
    let reads = "\n#[get(\"/name/{id}\", read_only)]\npub fn name_of(id: String) -> Result<Json<String>> {\n    Ok(Json(acloud::files::get(&id)?.name))\n}\n";
    let sections = "\n[[opens]]\nextensions = [\"txt\"]\npath = \"/open/{file}\"\nwrite = true\n\n[[creates]]\nextension = \"txt\"\ntemplate = \"blank.txt\"\nnames = { en = \"Note\" }\n";
    std::fs::write(folder.join("plugin.toml"), sections)?;

    let refused = workshop.refuse("papers", &["check"]);
    assert!(refused.contains("acloud::files"), "{refused}");

    std::fs::write(&source, format!("{code}{reads}"))?;
    let refused = workshop.refuse("papers", &["check"]);
    assert!(refused.contains("[[creates]]"), "{refused}");

    std::fs::create_dir_all(folder.join("assets"))?;
    std::fs::write(folder.join("assets/blank.txt"), "")?;
    workshop.succeed("papers", &["package"]);
    let manifest = workshop.file("papers/target/acloud/manifest.toml")?;
    assert!(manifest.contains("[[opens]]"), "{manifest}");
    assert!(manifest.contains("template = \"blank.txt\""), "{manifest}");
    let file = std::fs::File::open(folder.join("target/acloud/papers-0.1.0.acpkg"))?;
    let unpacked = zstd::decode_all(file)?;
    let mut archive = tar::Archive::new(unpacked.as_slice());
    let mut names = Vec::new();
    for entry in archive.entries()? {
        names.push(entry?.path()?.display().to_string());
    }
    assert!(
        names.iter().any(|name| name == "assets/blank.txt"),
        "{names:?}"
    );
    Ok(())
}
