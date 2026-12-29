//! A plugin that draws an area itself, from its source to the signed package.

mod common;
mod drawing;

use std::path::Path;

use acloud_cli::package;
use common::{TestResult, Workshop};
use drawing::{SCRIPT, STYLE, write};

fn refused(workshop: &Workshop, folder: &Path, path: &str, text: &str, command: &str) -> String {
    let held = std::fs::read_to_string(folder.join(path)).ok();
    write(folder, path, text).unwrap_or_else(|error| panic!("{error}"));
    let why = workshop.refuse("draw", &[command]);
    let restored = match held {
        Some(text) => write(folder, path, &text),
        None => std::fs::remove_file(folder.join(path)),
    };
    restored.unwrap_or_else(|error| panic!("{error}"));
    why
}

fn mistakes_are_explained(workshop: &Workshop, folder: &Path) {
    let page = r#"{"icon":"note","nav":[],"surfaces":{"a":{"script":"a.js"}}}"#;
    let named = r#"{"name":"Draw","icon":"note","nav":[]}"#;
    let wrong_type = SCRIPT.replace("sized(20)", "sized('20')");
    let lost_font = STYLE.replace("hand.woff2", "lost.woff2");
    let cases = [
        ("page/page.json", page, "build", "leave it out"),
        ("page/page.json", named, "check", "listing.toml"),
        (
            "surface/helper.ts",
            "export const a = 1",
            "build",
            "needs a default export",
        ),
        (
            "surface/editor.tsx",
            "export default 1",
            "build",
            "already a script named editor",
        ),
        (
            "surface/My_Editor.ts",
            "export default 1",
            "build",
            "small letters",
        ),
        (
            "surface/editor.css",
            &lost_font,
            "build",
            "is not a file in surface/assets/",
        ),
        (
            "surface/editor.ts",
            &wrong_type,
            "check",
            "surface/editor.ts",
        ),
        ("surface/assets/editor.js", "1", "package", "would both be"),
    ];
    for (path, text, command, expected) in cases {
        let why = refused(workshop, folder, path, text, command);
        assert!(why.contains(expected), "{path}: {why}");
    }
}

const KEEPS: &str = "[device]\nkeeps = true\n";
const HAS_ITS_OWN_STORE: &str = "import type { SurfaceArea } from '@a-cloud/ui/surface'

const own = { store: new Map([['store', 1]]) }

export default (surface: SurfaceArea): void => surface.send('size', own.store.size)
";

fn using(statement: &str) -> String {
    format!(
        "import type {{ SurfaceArea }} from '@a-cloud/ui/surface'

export default async function draw(surface: SurfaceArea): Promise<void> {{
  {statement}
}}
"
    )
}

#[test]
fn a_script_that_keeps_data_on_the_device_says_so() -> TestResult {
    let workshop = Workshop::new("surfaces-keep")?;
    workshop.succeed("", &["new", "draw"]);
    let folder = workshop.root.join("draw");
    drawing::add(&folder)?;
    let declared = std::fs::read_to_string(folder.join("plugin.toml")).unwrap_or_default();

    for statement in [
        "await surface.store.keys()",
        "const { store } = surface; await store.keys()",
        "const { store: kept } = surface; await kept.keys()",
        "await surface['store'].keys()",
        "const { ...all } = surface; await all.store.keys()",
    ] {
        let why = refused(
            &workshop,
            &folder,
            "surface/keeper.ts",
            &using(statement),
            "check",
        );
        assert!(
            why.contains("surface/keeper.ts:4 uses surface.store"),
            "{statement}: {why}"
        );
        assert!(why.contains("[device]\nkeeps = true"), "{why}");
    }

    write(&folder, "surface/keeper.ts", HAS_ITS_OWN_STORE)?;
    workshop.succeed("draw", &["check"]);
    let idle = refused(
        &workshop,
        &folder,
        "plugin.toml",
        &format!("{declared}\n{KEEPS}"),
        "check",
    );
    assert!(
        idle.contains("no script in surface/ uses surface.store"),
        "{idle}"
    );

    write(&folder, "plugin.toml", &format!("{declared}\n{KEEPS}"))?;
    write(
        &folder,
        "surface/keeper.ts",
        &using("await surface.store.keys()"),
    )?;
    workshop.succeed("draw", &["check"]);
    workshop.succeed("draw", &["package"]);
    let packed = package::unpack(&std::fs::read(
        folder.join("target/acloud/draw-0.1.0.acpkg"),
    )?)?;
    let manifest = String::from_utf8_lossy(&packed["manifest.toml"]).into_owned();
    assert!(manifest.contains("\"acloud:device-store\""), "{manifest}");
    Ok(())
}

#[test]
fn an_author_writes_the_script_and_nothing_else() -> TestResult {
    let workshop = Workshop::new("surfaces")?;
    workshop.succeed("", &["new", "draw"]);
    let folder = workshop.root.join("draw");
    let output = folder.join("target/acloud");

    workshop.succeed("draw", &["package"]);
    let plain = std::fs::read(output.join("draw-0.1.0.acpkg"))?;
    let plain = package::unpack(&plain)?;
    assert!(!String::from_utf8_lossy(&plain["manifest.toml"]).contains("acloud:surface"));
    assert!(
        !plain
            .keys()
            .any(|path| path.ends_with(".js") && path.starts_with("assets/"))
    );

    drawing::add(&folder)?;
    workshop.succeed("draw", &["package"]);
    let packed = package::unpack(&std::fs::read(output.join("draw-0.1.0.acpkg"))?)?;
    let text = |path: &str| String::from_utf8_lossy(&packed[path]).into_owned();
    assert!(text("manifest.toml").contains("\"acloud:surface\""));
    assert!(text("page/page.json").contains(r#""surfaces":{"editor":{"script":"editor.js"}}"#));
    assert!(text("assets/editor.js").contains("export{"));
    assert!(text("assets/editor.css").contains("url(./fonts/hand.woff2)"));
    assert_eq!(text("assets/fonts/hand.woff2"), "font");
    assert!(packed.contains_key("assets/icon.svg"));
    assert!(!folder.join("assets/editor.js").exists());

    mistakes_are_explained(&workshop, &folder);

    std::fs::remove_dir_all(folder.join("surface"))?;
    workshop.succeed("draw", &["package"]);
    let after = package::unpack(&std::fs::read(output.join("draw-0.1.0.acpkg"))?)?;
    assert_eq!(
        after.keys().collect::<Vec<_>>(),
        plain.keys().collect::<Vec<_>>()
    );
    Ok(())
}
