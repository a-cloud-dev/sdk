mod checks;
mod folder;

use std::path::{Path, PathBuf};

use crate::build::Bench;
use crate::commands;
use crate::compat::{self, Snapshot};
use crate::index;
use crate::keys::{self, Signer};
use crate::messages::finish as messages;
use crate::project::Project;
use crate::{Result, api, events, licences, listing, package};

use folder::Folder;

struct Release {
    bytes: Vec<u8>,
    api: Vec<api::Offered>,
    events: Option<String>,
}

fn prepare(project: &Project) -> Result<Release> {
    licences::require_files(project)?;
    let output = commands::check(project, &mut Bench::release())?;
    let listed = listing::load(project)?;
    commands::compile_tests(project)?;
    let manifest = project.read(&project.output().join("manifest.toml"))?;
    let bytes = package::released(project, &manifest, &output.built.component, &listed)?;
    Ok(Release {
        bytes,
        api: output.built.api,
        events: output.built.events,
    })
}

fn web_address(text: &str) -> Result<String> {
    let is_web = ["https://", "http://"].iter().any(|scheme| {
        text.strip_prefix(scheme)
            .is_some_and(|rest| !rest.is_empty() && !rest.starts_with('/'))
    });
    if !is_web || text.contains(char::is_whitespace) || text.contains(['?', '#']) {
        return Err(messages::bad_address(text));
    }
    Ok(format!("{}/", text.trim_end_matches('/')))
}

fn author(project: &Project) -> Result<String> {
    let text = project.read(&project.root.join("Cargo.toml"))?;
    let table: toml::Table = text.parse().unwrap_or_default();
    let first = table
        .get("package")
        .and_then(|package| package.get("authors"))
        .and_then(toml::Value::as_array)
        .and_then(|authors| authors.first())
        .and_then(toml::Value::as_str)
        .unwrap_or_default();
    let name = first.split_once('<').map_or(first, |(name, _)| name);
    Ok(name.trim().to_owned())
}

fn add(
    project: &Project,
    folder: &mut Folder,
    signer: &Signer,
    release: &Release,
    url: Option<&str>,
) -> Result<PathBuf> {
    let base = match url {
        Some(url) => web_address(url)?,
        None => folder.address().ok_or_else(messages::address_needed)?,
    };
    let place = format!("{}/{}", project.name, project.version);
    let file = package::file_name(&project.name, &project.version);
    let download = format!("{base}{place}/{file}");
    let files = package::unpack(&release.bytes)?;
    let entry = index::entry(&release.bytes, &files, signer, &download, &author(project)?)?;
    let target = folder.root().join(&place);
    for art in &entry.artwork {
        project.write(&target.join(&art.path), &art.bytes)?;
    }
    compat::write_interfaces(project, &target, &release.api)?;
    if let Some(events) = &release.events {
        project.write(&target.join(events::FILE), events.as_bytes())?;
    }
    project.write(&target.join(&file), &release.bytes)?;
    folder.put(&project.name, entry.value);
    folder.save(signer)?;
    Ok(target.join(file))
}

pub fn publish(project: &Project, to: &Path, url: Option<&str>) -> Result<PathBuf> {
    let signer = keys::existing()?.ok_or_else(messages::no_key)?;
    let release = prepare(project)?;
    let mut folder = Folder::open(to, &signer)?;
    let events = release.events.as_deref();
    let offered = Snapshot {
        interfaces: release.api.iter().map(|api| api.text.clone()).collect(),
        events: events
            .map(|text| events::parse(text, &project.name))
            .transpose()?,
    };
    checks::fits(project, &folder, &release.bytes, &offered)?;
    add(project, &mut folder, &signer, &release, url)
}
