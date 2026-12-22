use std::collections::BTreeMap;
use std::path::Path;

use crate::messages::finish as messages;
use crate::project::Project;
use crate::{Result, api, events, messages as general, package};

use super::folder::Folder;

fn numbers(version: &str) -> Vec<u64> {
    version
        .split('.')
        .map(|part| part.parse().unwrap_or_default())
        .collect()
}

fn migrations(files: &BTreeMap<String, Vec<u8>>) -> impl Iterator<Item = (&str, &[u8])> {
    files.iter().filter_map(|(path, bytes)| {
        path.strip_prefix("migrations/")
            .map(|name| (name, bytes.as_slice()))
    })
}

fn number(name: &str) -> u64 {
    name.split('_')
        .next()
        .and_then(|digits| digits.parse().ok())
        .unwrap_or_default()
}

fn tables_fit(before: &[u8], now: &[u8]) -> Result<()> {
    let before = package::unpack(before)?;
    let now = package::unpack(now)?;
    let current: BTreeMap<&str, &[u8]> = migrations(&now).collect();
    if let Some((name, _)) = migrations(&before).find(|(name, sql)| current.get(name) != Some(sql))
    {
        return Err(messages::migration_changed(name));
    }
    let newest = migrations(&before).map(|(name, _)| number(name)).max();
    let published: BTreeMap<&str, &[u8]> = migrations(&before).collect();
    let behind = current
        .keys()
        .find(|name| !published.contains_key(*name) && newest.is_some_and(|n| number(name) <= n));
    match behind {
        Some(name) => Err(messages::migration_behind(name)),
        None => Ok(()),
    }
}

fn functions_fit(before: &str, now: Option<&str>) -> Result<()> {
    match now {
        Some(now) => api::check(before, now),
        None => {
            let gone = ["every offered function was removed".to_owned()];
            Err(general::breaking_change(&gone, 1))
        }
    }
}

/// What other plugins use of the new version.
pub struct Offered<'a> {
    pub api: Option<&'a str>,
    pub events: Option<&'a str>,
}

fn heard_fit(project: &Project, place: &Path, now: Option<&str>) -> Result<()> {
    let before = place.join(events::FILE);
    if !before.exists() {
        return Ok(());
    }
    events::require_kept(&project.read(&before)?, project, now)
}

pub fn fits(project: &Project, folder: &Folder, bytes: &[u8], now: &Offered) -> Result<()> {
    let file = package::file_name(&project.name, &project.version);
    let target = folder
        .root()
        .join(&project.name)
        .join(&project.version)
        .join(file);
    if target.exists() {
        let found = std::fs::read(&target).map_err(|e| general::file(&target, e))?;
        if found != bytes {
            return Err(messages::already_published(&project.version));
        }
    }
    let Some(last) = folder.published(&project.name) else {
        return Ok(());
    };
    if numbers(&project.version) < numbers(last) {
        return Err(messages::older_than_published(&project.version, last));
    }
    let place = folder.root().join(&project.name).join(last);
    let package = place.join(package::file_name(&project.name, last));
    let before = std::fs::read(&package).map_err(|_| messages::published_file_missing(&package))?;
    tables_fit(&before, bytes)?;
    let offered = place.join("api.wit");
    if offered.exists() {
        functions_fit(&project.read(&offered)?, now.api)?;
    }
    heard_fit(project, &place, now.events)
}
