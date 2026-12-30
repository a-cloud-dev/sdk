//! What each command does, step by step.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::build::{self, Bench, Built};
use crate::compat::{self, Report, Snapshot};
use crate::key_names;
use crate::manifest::{self, ENTRY};
use crate::messages::compat as compat_messages;
use crate::outgoing;
use crate::project::Project;
use crate::reads_all;
use crate::stack::{Database, secrets};
use crate::{
    Failure, Result, begins, declared, events, licences, listing, messages, openers, origin,
    package, package_files, page, schema, surfaces,
};

pub struct Output {
    pub built: Built,
    pub manifest: String,
}

/// Compiles the plugin and writes it with its manifest to `target/acloud`.
pub fn build(project: &Project, bench: &mut Bench) -> Result<Output> {
    let listing = listing::load(project)?;
    let declared = declared::load(project)?;
    let built = build::compiled(project, bench)?;
    page::name(project, &listing.names)?;
    declared.compare(&built.imports)?;
    outgoing::compare(&declared, &built)?;
    declared.compare_served(&build::exports(&built.component)?)?;
    declared.compare_settings(&built.facts.settings)?;
    key_names::check(project, &declared)?;
    package_files::brought(project)?;
    openers::check(project, &declared.opens, &declared.creates, &built.imports)?;
    begins::check(project, &declared.begins, &built.imports)?;
    reads_all::check(&declared.reads_all, &built.imports)?;
    let recorded = schema::require_recorded(project, &built.facts.tables)?;
    schema::require_runnable(project)?;
    let floor = (recorded.migration > 0).then_some(recorded.floor);
    let derived = manifest::derive(project, &built, listing, declared, floor);
    let manifest = manifest::text(&derived)?;
    let output = project.output();
    project.write(&output.join(ENTRY), &built.component)?;
    project.write(&output.join("manifest.toml"), manifest.as_bytes())?;
    compat::write_interfaces(project, &output, &built.api)?;
    keep(project, &output.join(events::FILE), built.events.as_deref())?;
    Ok(Output { built, manifest })
}

/// Writes the file, or removes one of an earlier build.
fn keep(project: &Project, path: &Path, text: Option<&str>) -> Result<()> {
    match text {
        Some(text) => project.write(path, text.as_bytes()),
        None if path.exists() => std::fs::remove_file(path).map_err(|e| messages::file(path, e)),
        None => Ok(()),
    }
}

fn released(project: &Project) -> PathBuf {
    project.root.join("released")
}

fn offered_now(project: &Project, built: &Built) -> Result<Snapshot> {
    let events = built.events.as_deref();
    Ok(Snapshot {
        interfaces: built.api.iter().map(|api| api.text.clone()).collect(),
        events: events
            .map(|text| events::parse(text, &project.name))
            .transpose()?,
    })
}

/// Compares what was built with a release: the files in `released`, or the
/// package or folder named by `against`.
pub fn compare(project: &Project, built: &Built, against: Option<&Path>) -> Result<Report> {
    let before = match against {
        Some(path) if path.is_dir() => Snapshot::in_folder(project, path)?,
        Some(path) => Snapshot::in_package(project, path)?,
        None => Snapshot::in_folder(project, &released(project))?,
    };
    if against.is_some() && before.is_empty() {
        return Err(compat_messages::nothing_released());
    }
    compat::compare(&before, &offered_now(project, built)?, &project.version)
}

/// Builds and compares what is offered with what was released.
pub fn check(project: &Project, bench: &mut Bench) -> Result<Output> {
    let output = build(project, bench)?;
    surfaces::check(project)?;
    compat::require(&compare(project, &output.built, None)?)?;
    Ok(output)
}

/// Looks through everything that would be packed.
pub fn require_untold(project: &Project, output: &Output) -> Result<()> {
    let listing = listing::load(project)?;
    let component = &output.built.component;
    let files = package::contents(project, &output.manifest, component, &listing)?;
    origin::require_untold(files.iter().map(|(path, bytes)| (path, bytes)))
}

pub fn package(project: &Project) -> Result<PathBuf> {
    licences::require_files(project)?;
    let output = check(project, &mut Bench::release())?;
    let written = project.read(&project.output().join("manifest.toml"))?;
    let verified = manifest::verify(&written, &output.built.component, output.built.draws)?;
    let listed = listing::load(project)?;
    if verified.icon != listed.icon {
        return Err(messages::manifest_differs("the icon"));
    }
    let path = package::write(project, &written, &output.built.component, &listed)?;
    compat::write_interfaces(project, &released(project), &output.built.api)?;
    let events = output.built.events.as_deref();
    keep(project, &released(project).join(events::FILE), events)?;
    Ok(path)
}

pub fn migrate(
    project: &Project,
    name: Option<&str>,
    allow_data_loss: bool,
) -> Result<Option<schema::Written>> {
    let built = build::compiled(project, &mut Bench::quick())?;
    schema::migrate(project, &built.facts.tables, name, allow_data_loss)
}

pub fn test(project: &Project, arguments: &[String]) -> Result<()> {
    listing::load(project)?;
    let declared = declared::load(project)?;
    let built = build::compiled(project, &mut Bench::quick())?;
    declared.compare(&built.imports)?;
    outgoing::compare(&declared, &built)?;
    declared.compare_served(&build::exports(&built.component)?)?;
    declared.compare_settings(&built.facts.settings)?;
    key_names::check(project, &declared)?;
    schema::require_recorded(project, &built.facts.tables)?;
    let mut cargo = Command::new("cargo");
    cargo.arg("test").args(arguments).current_dir(&project.root);
    let secrets = secrets::load(&project.name)?;
    let database = Database::open(&project.name, "test-database", &secrets)?;
    cargo.env("DATABASE_URL", database.url());
    let status = cargo
        .status()
        .map_err(|error| messages::cannot_run("cargo", error))?;
    if status.success() {
        Ok(())
    } else {
        Err(messages::tests_failed())
    }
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
