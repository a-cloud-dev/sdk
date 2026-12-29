//! Follows the guide: writes every block to its file and runs every `acloud`
//! command, in the order a reader meets them.

mod common;

use common::{TestResult, Workshop};

const GUIDE: &str = include_str!("../../../guide/README.md");

const FAREWELL: &str = include_str!("guests/farewell_of_the_guide.rs");

struct Block<'a> {
    kind: &'a str,
    lines: Vec<&'a str>,
}

fn blocks(text: &str) -> Vec<Block<'_>> {
    let mut found = Vec::new();
    let mut open: Option<Block> = None;
    for line in text.lines() {
        match (line.strip_prefix("```"), open.take()) {
            (Some(kind), None) => {
                open = Some(Block {
                    kind,
                    lines: Vec::new(),
                });
            }
            (Some(_), Some(block)) => found.push(block),
            (None, Some(mut block)) => {
                block.lines.push(line);
                open = Some(block);
            }
            (None, None) => {}
        }
    }
    found
}

fn follow(workshop: &Workshop, folder: &mut Vec<String>, line: &str) {
    let words: Vec<&str> = line.split_whitespace().collect();
    match words.as_slice() {
        ["cd", path] => {
            for part in path.split('/') {
                if part == ".." {
                    folder.pop();
                } else {
                    folder.push(part.to_owned());
                }
            }
        }
        ["acloud-plugin", "dev", ..] => {}
        ["acloud-plugin", arguments @ ..] => {
            workshop.succeed(&folder.join("/"), arguments);
        }
        ["rustup" | "cargo" | "export", ..] => {}
        other => panic!("the guide has a command the test does not know: {other:?}"),
    }
}

#[test]
fn every_block_of_the_guide_works_as_written() -> TestResult {
    std::env::var("DATABASE_URL")?;
    let workshop = Workshop::new("guide")?;
    let mut folder = Vec::new();
    let mut files = 0;
    for block in blocks(GUIDE) {
        if block.kind == "sh" {
            for line in block.lines {
                follow(&workshop, &mut folder, line);
            }
            continue;
        }
        if let Some(path) = block.kind.strip_prefix("rust append=") {
            let path = workshop.root.join(path);
            let before = std::fs::read_to_string(&path)?;
            std::fs::write(path, format!("{before}\n{}\n", block.lines.join("\n")))?;
            files += 1;
            continue;
        }
        let path = block
            .kind
            .strip_prefix("rust file=")
            .or_else(|| block.kind.strip_prefix("toml file="))
            .ok_or_else(|| format!("a block nobody compiles: {}", block.kind))?;
        let text = format!("{}\n", block.lines.join("\n"));
        std::fs::write(workshop.root.join(path), text)?;
        files += 1;
    }
    assert_eq!(files, 10);
    std::fs::create_dir_all(workshop.root.join("contacts/tests"))?;
    std::fs::write(workshop.root.join("contacts/tests/farewell.rs"), FAREWELL)?;
    for plugin in ["notes", "contacts"] {
        workshop.succeed(plugin, &["test"]);
        workshop.succeed(plugin, &["check"]);
    }
    Ok(())
}
