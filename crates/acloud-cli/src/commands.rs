//! What each command does, step by step.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::build::{self, Built};
use crate::manifest::{self, ENTRY};
use crate::project::Project;
use crate::stack::{Stack, secrets};
use crate::{Failure, Result, api, declared, listing, messages, package, schema};

pub struct Output {
    pub built: Built,
    pub manifest: String,
}

/// Compiles the plugin and writes it with its manifest to `target/acloud`.
pub fn build(project: &Project) -> Result<Output> {
    let listing = listing::load(project)?;
    let declared = declared::load(project)?;
    let built = build::compiled(project)?;
    declared.compare(&built.imports)?;
    let recorded = schema::require_recorded(project, &built.facts.tables)?;
    let floor = (recorded.migration > 0).then_some(recorded.floor);
    let derived = manifest::derive(project, &built, listing, declared, floor);
    let manifest = manifest::text(&derived)?;
    let output = project.output();
    project.write(&output.join(ENTRY), &built.component)?;
    project.write(&output.join("manifest.toml"), manifest.as_bytes())?;
    let offered = output.join("api.wit");
    match &built.api {
        Some(api) => project.write(&offered, api.text.as_bytes())?,
        None if offered.exists() => {
            std::fs::remove_file(&offered).map_err(|e| messages::file(&offered, e))?;
        }
        None => {}
    }
    Ok(Output { built, manifest })
}

fn released(project: &Project) -> PathBuf {
    project.root.join("released").join("api.wit")
}

fn require_compatible(project: &Project, built: &Built) -> Result<()> {
    let path = released(project);
    if !path.exists() {
        return Ok(());
    }
    let before = project.read(&path)?;
    match &built.api {
        Some(api) => api::check(&before, &api.text),
        None => {
            let gone = ["every offered function was removed".to_owned()];
            Err(messages::breaking_change(&gone, 1))
        }
    }
}

/// Builds and compares the offered functions with the released ones.
pub fn check(project: &Project) -> Result<Output> {
    let output = build(project)?;
    require_compatible(project, &output.built)?;
    Ok(output)
}

pub fn package(project: &Project) -> Result<PathBuf> {
    let output = check(project)?;
    let written = project.read(&project.output().join("manifest.toml"))?;
    let verified = manifest::verify(&written, &output.built.component)?;
    let listed = listing::load(project)?;
    if verified.icon != listed.icon {
        return Err(messages::manifest_differs("the icon"));
    }
    let path = package::write(project, &written, &output.built.component, &listed)?;
    if let Some(api) = &output.built.api {
        project.write(&released(project), api.text.as_bytes())?;
    }
    Ok(path)
}

pub fn migrate(
    project: &Project,
    name: Option<&str>,
    allow_data_loss: bool,
) -> Result<Option<schema::Written>> {
    let built = build::compiled(project)?;
    schema::migrate(project, &built.facts.tables, name, allow_data_loss)
}

pub fn test(project: &Project, arguments: &[String]) -> Result<()> {
    listing::load(project)?;
    let declared = declared::load(project)?;
    let built = build::compiled(project)?;
    declared.compare(&built.imports)?;
    schema::require_recorded(project, &built.facts.tables)?;
    let mut cargo = Command::new("cargo");
    cargo.arg("test").args(arguments).current_dir(&project.root);
    if std::env::var_os("DATABASE_URL").is_none() {
        cargo.env("DATABASE_URL", test_database(project)?);
    }
    let status = cargo
        .status()
        .map_err(|error| messages::cannot_run("cargo", error))?;
    if status.success() {
        Ok(())
    } else {
        Err(messages::tests_failed())
    }
}

fn test_database(project: &Project) -> Result<String> {
    let secrets = secrets::load(&project.name)?;
    let port = Stack::new(&project.name)?.database(&secrets)?;
    Ok(format!(
        "postgres://acloud:{}@127.0.0.1:{port}/postgres",
        secrets.database
    ))
}

pub fn compile_tests(project: &Project) -> Result<()> {
    let status = Command::new("cargo")
        .args(["test", "--no-run"])
        .current_dir(&project.root)
        .status()
        .map_err(|error| messages::cannot_run("cargo", error))?;
    if status.success() {
        Ok(())
    } else {
        Err(messages::finish::tests_do_not_build())
    }
}

/// The plugin in the current folder.
pub fn current(directory: Option<&Path>) -> Result<Project> {
    let directory = match directory {
        Some(path) => path.to_path_buf(),
        None => std::env::current_dir().map_err(|error| Failure::new(error.to_string()))?,
    };
    Project::open(&directory)
}
