//! The licence texts of everything a released plugin brings along.

use std::path::PathBuf;

use acloud_licences::{List, Problem, Program, Shipped, collect, render};

use crate::project::Project;
use crate::{Result, messages};

/// Where a package holds the texts of the software in it.
pub const FILE: &str = "THIRD-PARTY-LICENCES.txt";
const OWN: [&str; 2] = ["LICENSE", "NOTICE"];
const LIST: &str = "licences/list.toml";
const TARGET: &str = "wasm32-unknown-unknown";
const STANDARD: &str = "Rust standard library";

fn texts(project: &Project, brought: &[PathBuf]) -> std::result::Result<String, Problem> {
    let own = project.root.join(LIST);
    let shared = List::shared()?;
    let list = if own.is_file() {
        shared.with(&own)?
    } else {
        shared
    };
    let undeclared: Vec<String> = brought
        .iter()
        .filter(|file| file.extension().is_some_and(|ending| ending == "wasm"))
        .filter(|file| !list.declares(file))
        .map(|file| {
            file.strip_prefix(&project.root)
                .unwrap_or(file)
                .display()
                .to_string()
        })
        .collect();
    if !undeclared.is_empty() {
        return Err(Problem(format!(
            "{} does not say what it was built from. Name it in {LIST} under [[built]] or [[data]]",
            undeclared.join(", ")
        )));
    }
    let built = list.built();
    let targets: Vec<[&str; 1]> = built.iter().map(|one| [one.target.as_str()]).collect();
    let mut programs = vec![Program {
        root: &project.root,
        arguments: &[],
        targets: &[TARGET],
    }];
    for (one, target) in built.iter().zip(&targets) {
        programs.push(Program {
            root: &one.from,
            arguments: &[],
            targets: target,
        });
    }
    let has_page = project.root.join("page/index.tsx").is_file()
        && project.root.join("package.json").is_file();
    let shipped = Shipped {
        programs: &programs,
        page: has_page.then(|| project.root.clone()),
        page_tools: &[],
        data: &[STANDARD],
    };
    let packages = collect(&shipped, &list)?;
    let open: Vec<String> = List::open(&packages)
        .into_iter()
        .chain(List::held(&packages))
        .map(|open| format!("{} ({})", open.name, open.what))
        .collect();
    if !open.is_empty() {
        return Err(Problem(format!("not cleared: {}", open.join(", "))));
    }
    Ok(render(
        &format!("Open source software in {}", project.name),
        &packages,
    ))
}

/// The files about licences that go into a released package.
pub fn files(project: &Project, brought: &[PathBuf]) -> Result<Vec<(String, Vec<u8>)>> {
    let mut files = Vec::new();
    for name in OWN {
        let path = project.root.join(name);
        if path.is_file() {
            let bytes = std::fs::read(&path).map_err(|error| messages::file(&path, error))?;
            files.push((name.to_owned(), bytes));
        }
    }
    let texts = texts(project, brought).map_err(messages::finish::licences_incomplete)?;
    files.push((FILE.to_owned(), texts.into_bytes()));
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_example_of_the_guide_is_read() -> std::result::Result<(), Box<dyn std::error::Error>> {
        let example = include_str!("../../../guide/licences.md")
            .split_once("```toml\n")
            .and_then(|(_, rest)| rest.split_once("```"))
            .map_or("", |(block, _)| block);
        let folder =
            std::env::temp_dir().join(format!("acloud-guide-licences-{}", std::process::id()));
        std::fs::create_dir_all(&folder)?;
        let path = folder.join("list.toml");
        std::fs::write(&path, example)?;

        let read = List::shared().and_then(|list| list.with(&path));

        std::fs::remove_dir_all(&folder)?;
        let from = read.map_err(|problem| problem.to_string())?.built();
        assert!(
            from.iter()
                .any(|built| built.file == "../surface/assets/engine.wasm")
        );
        Ok(())
    }
}
