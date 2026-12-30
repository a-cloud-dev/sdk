use std::path::PathBuf;

use super::*;

struct Folder(Project);

impl Folder {
    fn new(name: &str) -> std::io::Result<Self> {
        let root =
            std::env::temp_dir().join(format!("acloud-surface-{name}-{}", std::process::id()));
        let folder = Self(Project {
            root,
            name: "draw".to_owned(),
            version: "1.0.0".to_owned(),
        });
        folder.put("page/index.tsx", "")?;
        folder.put(
            "target/acloud/page.json",
            r#"{"surfaces":{"editor":{"script":"editor.js"}}}"#,
        )?;
        folder.put("target/acloud/assets/editor.js", "export default 1")?;
        Ok(folder)
    }

    fn path(&self, path: &str) -> PathBuf {
        self.0.root.join(path)
    }

    fn put(&self, path: &str, text: &str) -> std::io::Result<()> {
        let path = self.path(path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, text)
    }

    fn put_empty(&self, path: &str, bytes: u64) -> std::io::Result<()> {
        self.put(path, "")?;
        let file = std::fs::File::options().write(true).open(self.path(path))?;
        file.set_len(bytes)
    }

    fn paths(&self) -> Vec<String> {
        assets(&self.0, &["assets/icon.svg"])
            .map(|found| found.into_iter().map(|asset| asset.path).collect())
            .unwrap_or_default()
    }

    fn problem(&self) -> String {
        assets(&self.0, &["assets/icon.svg"])
            .err()
            .map(|failure| failure.to_string())
            .unwrap_or_default()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0.root);
    }
}

#[test]
fn scripts_and_what_they_load_go_to_one_folder() -> std::io::Result<()> {
    let folder = Folder::new("one")?;
    folder.put("surface/assets/engine.wasm", "x")?;
    folder.put("surface/assets/fonts/hand.woff2", "x")?;
    folder.put("surface/assets/.DS_Store", "x")?;

    let expected = [
        "assets/editor.js",
        "assets/engine.wasm",
        "assets/fonts/hand.woff2",
    ];
    assert_eq!(folder.paths(), expected);
    Ok(())
}

#[test]
fn a_page_without_surfaces_packs_nothing() -> std::io::Result<()> {
    let folder = Folder::new("none")?;
    folder.put("target/acloud/page.json", r#"{"name":"Notes"}"#)?;
    folder.put("surface/assets/engine.wasm", "x")?;

    assert_eq!(assets(&folder.0, &[]).ok(), Some(Vec::new()));
    Ok(())
}

#[test]
fn two_files_with_one_name_are_both_named() -> std::io::Result<()> {
    let folder = Folder::new("twice")?;
    folder.put("surface/assets/icon.svg", "x")?;
    let problem = folder.problem();
    assert!(
        problem.contains("assets/icon.svg of the listing"),
        "{problem}"
    );
    assert!(problem.contains("surface/assets/icon.svg"), "{problem}");

    std::fs::remove_file(folder.path("surface/assets/icon.svg"))?;
    folder.put("surface/assets/editor.js", "x")?;
    let problem = folder.problem();
    assert!(
        problem.contains("built script surface/editor.js"),
        "{problem}"
    );
    Ok(())
}

#[test]
fn names_and_types_the_server_refuses_are_found_before() -> std::io::Result<()> {
    for file in ["program.exe", "two words.png", "engine"] {
        let folder = Folder::new("served")?;
        folder.put(&format!("surface/assets/{file}"), "x")?;
        let problem = folder.problem();
        assert!(
            problem.contains(file) && problem.contains("does not serve"),
            "{problem}"
        );
    }
    Ok(())
}

#[test]
fn one_file_and_all_files_have_the_limits_of_the_server() -> std::io::Result<()> {
    let folder = Folder::new("large")?;
    folder.put_empty("surface/assets/a.wasm", MAX_FILE_BYTES)?;
    assert_eq!(folder.problem(), "");
    folder.put_empty("surface/assets/b.wasm", MAX_FILE_BYTES + 1)?;
    let problem = folder.problem();
    assert!(
        problem.contains("b.wasm has 33 MiB") && problem.contains("32 MiB"),
        "{problem}"
    );

    for name in ["b", "c", "d"] {
        folder.put_empty(&format!("surface/assets/{name}.wasm"), MAX_FILE_BYTES)?;
    }
    let problem = folder.problem();
    assert!(
        problem.contains("129 MiB together") && problem.contains("128 MiB"),
        "{problem}"
    );
    Ok(())
}

#[test]
fn files_the_plugin_reads_count_with_the_assets() -> std::io::Result<()> {
    let folder = Folder::new("counted")?;
    folder.put("plugin.toml", "package_files = \"data\"")?;
    folder.put_empty("surface/assets/a.wasm", MAX_FILE_BYTES - 1024)?;
    for name in ["a", "b", "c"] {
        folder.put_empty(&format!("data/{name}.words"), MAX_FILE_BYTES)?;
    }
    let counted = || crate::package::carried(&folder.0, &[]);
    assert!(counted().is_ok_and(|files| files.len() == 5));

    folder.put_empty("data/d.words", 2048)?;

    let problem = counted().err().map(|failure| failure.to_string());
    assert!(problem.is_some_and(|text| text.contains("129 MiB together")));
    Ok(())
}

#[test]
fn a_script_needs_a_page_but_its_tests_and_types_do_not() -> std::io::Result<()> {
    let folder = Folder::new("page")?;
    folder.put("surface/editor.test.ts", "")?;
    folder.put("surface/shapes.d.ts", "")?;
    assert!(require_page(&folder.0).is_ok());
    folder.put("surface/editor.tsx", "")?;
    assert!(require_page(&folder.0).is_err_and(|e| e.to_string().contains("page/index.tsx")));
    Ok(())
}
