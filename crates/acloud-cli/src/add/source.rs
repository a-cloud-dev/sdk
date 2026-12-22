//! Finds what another plugin offers: its functions and its events.

use std::path::Path;

use crate::events::{self, Description};
use crate::{Result, api, facts, messages};

pub(super) struct Found {
    pub api: Option<String>,
    /// The events as written and as read.
    pub events: Option<(String, Description)>,
}

fn optional_text(file: &Path) -> Result<Option<String>> {
    if !file.is_file() {
        return Ok(None);
    }
    std::fs::read_to_string(file)
        .map(Some)
        .map_err(|error| messages::file(file, error))
}

fn described(text: Option<String>, name: &str) -> Result<Option<(String, Description)>> {
    text.map(|text| events::parse(&text, name).map(|read| (text, read)))
        .transpose()
}

fn found(api: Option<String>, text: Option<String>, name: &str) -> Result<Found> {
    let events = described(text, name)?;
    if api.is_none() && events.is_none() {
        return Err(messages::offers_nothing(name));
    }
    Ok(Found { api, events })
}

fn in_folder(folder: &Path, name: &str) -> Result<Found> {
    let built = folder.join("target").join("acloud");
    for candidate in [folder.join("released"), built] {
        let api = optional_text(&candidate.join("api.wit"))?;
        let text = optional_text(&candidate.join(events::FILE))?;
        if api.is_some() || text.is_some() {
            return found(api, text, name);
        }
    }
    Err(messages::plugin_not_found(name, folder))
}

/// A built plugin says both itself.
fn in_component(file: &Path, name: &str) -> Result<Found> {
    let bytes = std::fs::read(file).map_err(|e| messages::file(file, e))?;
    let newest = api::offered(&bytes, name)?.into_iter().next();
    let version = newest
        .as_ref()
        .map_or_else(|| "0.0.0".to_owned(), |offered| offered.version.clone());
    let api = newest.map(|offered| offered.text);
    let facts = facts::read(&bytes)?;
    let description = Description {
        plugin: name.to_owned(),
        version,
        events: facts.events.into_values().collect(),
    };
    let text = if description.events.is_empty() {
        None
    } else {
        Some(toml::to_string(&description).map_err(messages::unreadable_build)?)
    };
    found(api, text, name)
}

pub(super) fn read(source: &Path, name: &str) -> Result<Found> {
    if source.is_dir() {
        return in_folder(source, name);
    }
    if !source.is_file() {
        return Err(messages::plugin_not_found(name, source));
    }
    if source.extension().is_some_and(|ext| ext == "wasm") {
        return in_component(source, name);
    }
    let text = optional_text(source)?;
    if source.extension().is_some_and(|ext| ext == "toml") {
        return found(None, text, name);
    }
    let beside = optional_text(&source.with_file_name(events::FILE))?;
    found(text, beside, name)
}
