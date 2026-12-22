//! What a release offered: its interfaces, the newest first, and its events.

use std::path::Path;

use crate::events::{self, Description};
use crate::project::Project;
use crate::{Result, api, messages, package};

use super::version;

#[derive(Debug, Default)]
pub struct Snapshot {
    pub interfaces: Vec<String>,
    pub events: Option<Description>,
}

fn older_name(found: &semver::Version) -> String {
    match version::line(found) {
        (0, 0, patch) => format!("api-v0.0.{patch}.wit"),
        (0, minor, _) => format!("api-v0.{minor}.wit"),
        (major, ..) => format!("api-v{major}.wit"),
    }
}

fn is_interface_file(name: &str) -> bool {
    name == "api.wit" || (name.starts_with("api-v") && name.ends_with(".wit"))
}

fn entries(folder: &Path) -> Result<Vec<String>> {
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    let failed = |error| messages::file(folder, error);
    let mut names = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(failed)? {
        names.push(
            entry
                .map_err(failed)?
                .file_name()
                .to_string_lossy()
                .into_owned(),
        );
    }
    names.sort();
    Ok(names)
}

/// Writes the interfaces to `folder`: the newest as `api.wit`, the lines kept
/// beside it as `api-v1.wit`. Files of lines no longer offered are removed.
pub fn write_interfaces(project: &Project, folder: &Path, offered: &[api::Offered]) -> Result<()> {
    for name in entries(folder)?
        .iter()
        .filter(|name| is_interface_file(name))
    {
        let path = folder.join(name);
        std::fs::remove_file(&path).map_err(|error| messages::file(&path, error))?;
    }
    for (at, found) in offered.iter().enumerate() {
        let name = if at == 0 {
            "api.wit".to_owned()
        } else {
            let parsed = found.version.parse().map_err(messages::unreadable_build)?;
            older_name(&parsed)
        };
        project.write(&folder.join(name), found.text.as_bytes())?;
    }
    Ok(())
}

impl Snapshot {
    /// What the files of a `released` or publish folder say.
    pub fn in_folder(project: &Project, folder: &Path) -> Result<Self> {
        let mut found = Self::default();
        for name in entries(folder)? {
            let path = folder.join(&name);
            if is_interface_file(&name) {
                found.interfaces.push(project.read(&path)?);
            } else if name == events::FILE {
                found.events = Some(events::parse(&project.read(&path)?, &project.name)?);
            }
        }
        Ok(found)
    }

    /// What a packaged plugin offers.
    pub fn in_package(project: &Project, file: &Path) -> Result<Self> {
        let bytes = std::fs::read(file).map_err(|error| messages::file(file, error))?;
        let files = package::unpack(&bytes)?;
        let component = files
            .get(crate::manifest::ENTRY)
            .ok_or_else(|| messages::unreadable_build("the package holds no plugin"))?;
        let offered = api::offered(component, &project.name)?;
        let manifest = files.get("manifest.toml").map(Vec::as_slice);
        let manifest = std::str::from_utf8(manifest.unwrap_or_default())
            .map_err(messages::unreadable_build)?;
        let manifest: crate::manifest::Manifest =
            toml::from_str(manifest).map_err(messages::unreadable_build)?;
        Ok(Self {
            interfaces: offered.into_iter().map(|found| found.text).collect(),
            events: (!manifest.events.is_empty()).then(|| Description {
                plugin: project.name.clone(),
                version: manifest.version,
                events: manifest.events,
            }),
        })
    }

    pub fn is_empty(&self) -> bool {
        self.interfaces.is_empty() && self.events.is_none()
    }
}
