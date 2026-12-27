//! What a plugin brings along: every named file is there, and none tells who built it.

mod common;
mod drawing;

use std::path::Path;

use common::{TestResult, Workshop};
use drawing::write;

const LIST: &str = r#"[[data]]
name = "Engine"
licence = "CC0-1.0"
source = "https://example.test"
files = ["../surface/assets/engine.wasm", "../surface/assets/engine.js"]
"#;

fn home() -> Result<String, &'static str> {
    let home = std::env::home_dir().ok_or("no home folder")?;
    Ok(home.display().to_string())
}

fn a_missing_file_stops_the_package(workshop: &Workshop, folder: &Path) -> TestResult {
    write(folder, "licences/list.toml", LIST)?;
    write(folder, "surface/assets/engine.js", "export {}")?;
    for command in [&["package"][..], &["publish", "--to", "../shelf"]] {
        let refused = workshop.refuse("draw", command);
        assert!(refused.contains("surface/assets/engine.wasm"), "{refused}");
        assert!(!refused.contains("engine.js"), "{refused}");
        assert!(!refused.contains("Compiling"), "{refused}");
    }
    workshop.succeed("draw", &["check"]);
    Ok(())
}

fn a_script_nobody_named_stops_the_package(workshop: &Workshop, folder: &Path) -> TestResult {
    write(folder, "surface/assets/engine.wasm", "\0asm")?;
    write(folder, "surface/assets/other.js", "export {}")?;
    let refused = workshop.refuse("draw", &["package"]);
    assert!(refused.contains("surface/assets/other.js"), "{refused}");
    std::fs::remove_file(folder.join("surface/assets/other.js"))?;
    Ok(())
}

fn a_file_with_the_home_folder_is_named(workshop: &Workshop, folder: &Path) -> TestResult {
    let home = home()?;
    let told = format!("\0asm{home}/.cargo/registry/src/lib.rs");
    write(folder, "surface/assets/engine.wasm", &told)?;
    for command in ["package", "check"] {
        let refused = workshop.refuse("draw", &[command]);
        let why = refused.split("error: ").last().unwrap_or_default();
        assert!(why.contains("assets/engine.wasm"), "{refused}");
        assert!(!why.contains("component.wasm"), "{refused}");
        assert!(!why.contains(&home), "{refused}");
    }
    write(folder, "surface/assets/engine.wasm", "\0asm")?;
    Ok(())
}

#[test]
fn what_a_plugin_brings_is_there_and_does_not_tell_who_built_it() -> TestResult {
    let workshop = Workshop::new("brought")?;
    workshop.succeed("", &["new", "draw"]);
    workshop.succeed("", &["keys"]);
    let folder = workshop.root.join("draw");
    drawing::add(&folder)?;

    a_missing_file_stops_the_package(&workshop, &folder)?;
    a_script_nobody_named_stops_the_package(&workshop, &folder)?;
    a_file_with_the_home_folder_is_named(&workshop, &folder)?;

    workshop.succeed("draw", &["package"]);
    let component = workshop.component("draw")?;
    let home = format!("{}/", home()?);
    let is_told = component
        .windows(home.len())
        .any(|part| part == home.as_bytes());
    assert!(!is_told, "the build wrote the home folder into the plugin");
    Ok(())
}
