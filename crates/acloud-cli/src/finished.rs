//! A package that is already built, read without the plugin it came from.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use crate::compat::Snapshot;
use crate::events::Description;
use crate::manifest::{self, ENTRY, Manifest};
use crate::messages::finish as messages;
use crate::project::{is_version, valid_name};
use crate::{Result, api, build, keys, messages as general, origin, package};

const MANIFEST: &str = "manifest.toml";
const PAGE: &str = "page/page.json";

#[derive(Debug)]
pub struct Finished {
    pub bytes: Vec<u8>,
    pub files: BTreeMap<String, Vec<u8>>,
    pub manifest: Manifest,
}

fn text<'a>(files: &'a BTreeMap<String, Vec<u8>>, name: &str) -> Result<&'a str> {
    let bytes = files.get(name).ok_or_else(|| messages::lacks(name))?;
    std::str::from_utf8(bytes).map_err(general::unreadable_build)
}

fn draws(files: &BTreeMap<String, Vec<u8>>) -> Result<bool> {
    if !files.contains_key(PAGE) {
        return Ok(false);
    }
    let page: Value =
        serde_json::from_str(text(files, PAGE)?).map_err(general::unreadable_build)?;
    let surfaces = page["surfaces"].as_object();
    Ok(surfaces.is_some_and(|found| !found.is_empty()))
}

/// The first thing `written` says and `understood` does not.
fn untold(written: &toml::Value, understood: Option<&toml::Value>, at: &str) -> Option<String> {
    let place = |name: &str| format!("{at}{name}");
    match (written, understood) {
        (toml::Value::Table(all), Some(toml::Value::Table(known))) => {
            all.iter().find_map(|(name, value)| match known.get(name) {
                None => Some(place(name)),
                found => untold(value, found, &format!("{}.", place(name))),
            })
        }
        (toml::Value::Array(all), Some(toml::Value::Array(known))) => {
            let mut pairs = all.iter().enumerate();
            pairs.find_map(|(number, value)| {
                untold(value, known.get(number), &format!("{at}{number}."))
            })
        }
        (one, Some(other)) if one == other => None,
        _ => Some(at.trim_end_matches('.').to_owned()),
    }
}

/// A right this program does not know must not pass unseen.
fn require_understood(written: &str, manifest: &Manifest) -> Result<()> {
    let table: toml::Table = written.parse().map_err(general::unreadable_build)?;
    let known = toml::Table::try_from(manifest).map_err(general::unreadable_build)?;
    let known = toml::Value::Table(known);
    untold(&toml::Value::Table(table), Some(&known), "")
        .map_or(Ok(()), |name| Err(messages::not_understood(&name)))
}

/// Reads a package and refuses one that is not what its name and its code say.
pub fn read(path: &Path) -> Result<Finished> {
    if path.extension().is_none_or(|found| found != "acpkg") {
        return Err(messages::not_a_package(path));
    }
    let bytes = package::load(path)?;
    let files = package::unpack(&bytes)?;
    let written = text(&files, MANIFEST)?;
    let component = files.get(ENTRY).ok_or_else(|| messages::lacks(ENTRY))?;
    let manifest = manifest::verify(written, component, draws(&files)?)?;
    require_understood(written, &manifest)?;
    if !valid_name(&manifest.id) {
        return Err(general::bad_name(&manifest.id));
    }
    if !is_version(&manifest.version) {
        return Err(general::bad_version(&manifest.version));
    }
    let named = package::file_name(&manifest.id, &manifest.version);
    if path.file_name().is_none_or(|found| found != named.as_str()) {
        return Err(messages::other_name(path, &named));
    }
    origin::require_untold(&files)?;
    Ok(Finished {
        bytes,
        files,
        manifest,
    })
}

impl Finished {
    fn component(&self) -> &[u8] {
        self.files.get(ENTRY).map_or(&[], Vec::as_slice)
    }

    pub fn sha256(&self) -> String {
        keys::sha256(&self.bytes)
    }

    pub fn imports(&self) -> Result<Vec<String>> {
        build::imports(self.component())
    }

    /// What it offers to other plugins.
    pub fn offered(&self) -> Result<Snapshot> {
        let Manifest { id, version, .. } = &self.manifest;
        let events = self.manifest.events.clone();
        let interfaces = api::offered(self.component(), id)?;
        Ok(Snapshot {
            interfaces: interfaces.into_iter().map(|found| found.text).collect(),
            events: (!events.is_empty()).then(|| Description {
                plugin: id.clone(),
                version: version.clone(),
                events,
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{require_understood, untold};

    fn first(written: &str, understood: &str) -> Option<String> {
        let read = |text: &str| text.parse().map(toml::Value::Table).ok();
        untold(&read(written)?, read(understood).as_ref(), "")
    }

    #[test]
    fn what_is_not_understood_is_named_with_its_place() {
        for (written, understood, expected) in [
            ("a = 1", "a = 1\nb = 2", None),
            ("a = 1\nb = 2", "a = 1", Some("b")),
            ("[a]\nx = 1\ny = 2", "[a]\nx = 1", Some("a.y")),
            ("[[a]]\nx = 1", "[[a]]\nx = 1", None),
            ("[[a]]\nx = 1\ny = 2", "[[a]]\nx = 1", Some("a.0.y")),
            ("a = [\"x\", \"y\"]", "a = [\"x\"]", Some("a.1")),
            ("a = 1", "a = 2", Some("a")),
        ] {
            assert_eq!(first(written, understood).as_deref(), expected, "{written}");
        }
    }

    /// The store compares a new version with the one before, which is older
    /// than this program.
    #[test]
    fn manifests_of_plugins_released_for_an_older_acloud_are_read() -> crate::Result<()> {
        for written in [
            include_str!("../tests/signed-before/0.8.0/calendar-3.10.0.toml"),
            include_str!("../tests/signed-before/0.8.0/projects-3.8.0.toml"),
        ] {
            let manifest = toml::from_str(written).map_err(crate::messages::unreadable_build)?;
            require_understood(written, &manifest)?;
        }
        Ok(())
    }
}
