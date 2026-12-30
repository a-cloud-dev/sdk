//! `package_files` in `plugin.toml`: from the folder to the package.

mod common;

use common::{TestResult, Workshop};

const READS: &str = "\n#[get(\"/words\", read_only)]\npub fn words() -> Result<Json<usize>> {\n    Ok(Json(acloud::package::read(\"words/en.txt\", 0, 5)?.len()))\n}\n";

#[test]
fn the_named_folder_is_packed_and_read() -> TestResult {
    let workshop = Workshop::new("package-files")?;
    workshop.succeed("", &["new", "reader"]);
    let folder = workshop.root.join("reader");
    let source = folder.join("src/lib.rs");
    let code = std::fs::read_to_string(&source)?;
    std::fs::write(&source, format!("{code}{READS}"))?;

    let refused = workshop.refuse("reader", &["check"]);
    assert!(refused.contains("package_files"), "{refused}");

    let held = std::fs::read_to_string(folder.join("plugin.toml")).unwrap_or_default();
    let named = format!("package_files = \"data\"\n{held}");
    std::fs::write(folder.join("plugin.toml"), named)?;
    let refused = workshop.refuse("reader", &["check"]);
    assert!(refused.contains("no files in data/"), "{refused}");

    std::fs::create_dir_all(folder.join("data/words"))?;
    std::fs::write(folder.join("data/words/en.txt"), "apple")?;
    std::fs::write(folder.join("data/a b.txt"), "")?;
    let refused = workshop.refuse("reader", &["check"]);
    assert!(refused.contains("data/a b.txt"), "{refused}");

    std::fs::remove_file(folder.join("data/a b.txt"))?;
    workshop.succeed("reader", &["package"]);
    let manifest = workshop.file("reader/target/acloud/manifest.toml")?;
    assert!(manifest.contains("package_files = \"data\""), "{manifest}");
    assert!(manifest.contains("min_acloud = \"0.8.4\""), "{manifest}");
    assert!(!manifest.contains("package-files"), "{manifest}");
    let file = std::fs::File::open(folder.join("target/acloud/reader-0.1.0.acpkg"))?;
    let unpacked = zstd::decode_all(file)?;
    let mut names = Vec::new();
    for entry in tar::Archive::new(unpacked.as_slice()).entries()? {
        names.push(entry?.path()?.display().to_string());
    }
    assert_eq!(names[0], "manifest.toml");
    assert!(names.contains(&"data/words/en.txt".to_owned()), "{names:?}");
    Ok(())
}
