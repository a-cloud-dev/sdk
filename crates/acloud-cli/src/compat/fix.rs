//! Writes the proposed versions where the author would.

use std::path::{Path, PathBuf};

use semver::Version;

use crate::messages::compat as messages;
use crate::project::Project;
use crate::{Result, messages as general};

use super::{At, Problem};

const DEFAULT: &str = "1.0.0";

fn sources(folder: &Path, found: &mut Vec<PathBuf>) -> Result<()> {
    let failed = |error| general::file(folder, error);
    for entry in std::fs::read_dir(folder).map_err(failed)? {
        let path = entry.map_err(failed)?.path();
        if path.is_dir() {
            sources(&path, found)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
    found.sort();
    Ok(())
}

fn version_in(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    let rest = trimmed
        .strip_prefix("#[acloud::export")
        .or_else(|| trimmed.strip_prefix("#[export"))?;
    if rest.starts_with(']') {
        return Some(DEFAULT);
    }
    let (_, value) = rest.split_once("version")?;
    value.split('"').nth(1)
}

fn raised(text: &str, from: &Version, to: &Version) -> Option<String> {
    let from = from.to_string();
    let line = text.lines().find(|line| version_in(line) == Some(&from))?;
    let indent = &line[..line.len() - line.trim_start().len()];
    let path = if line.contains("acloud::export") {
        "acloud::export"
    } else {
        "export"
    };
    let new = format!("{indent}#[{path}(version = \"{to}\")]");
    Some(text.replacen(line, &new, 1))
}

fn export(project: &Project, problem: &Problem) -> Result<String> {
    let mut files = Vec::new();
    sources(&project.root.join("src"), &mut files)?;
    for path in files {
        let text = project.read(&path)?;
        if let Some(changed) = raised(&text, &problem.current, &problem.proposed) {
            project.write(&path, changed.as_bytes())?;
            return Ok(format!(
                "{}: the interface is now version {}",
                path.strip_prefix(&project.root).unwrap_or(&path).display(),
                problem.proposed
            ));
        }
    }
    Err(messages::nowhere_to_write(&problem.proposed))
}

fn cargo(project: &Project, problem: &Problem) -> Result<String> {
    let path = project.root.join("Cargo.toml");
    let text = project.read(&path)?;
    let old = format!("version = \"{}\"", problem.current);
    if !text.contains(&old) {
        return Err(messages::nowhere_to_write(&problem.proposed));
    }
    let new = format!("version = \"{}\"", problem.proposed);
    project.write(&path, text.replacen(&old, &new, 1).as_bytes())?;
    Ok(format!(
        "Cargo.toml: the plugin is now version {}. Describe it in listing.toml.",
        problem.proposed
    ))
}

/// Sets the proposed versions and says what was changed.
pub fn apply(project: &Project, problems: &[Problem]) -> Result<Vec<String>> {
    problems
        .iter()
        .map(|problem| match problem.at {
            At::Interface => export(project, problem),
            At::Plugin => cargo(project, problem),
        })
        .collect()
}
