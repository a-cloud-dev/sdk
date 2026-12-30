//! The areas a page draws itself: scripts in `surface/` and what they load from
//! `surface/assets/`. Both are packed as `assets/`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use crate::messages::surfaces as messages;
use crate::page::node_missing;
use crate::project::Project;
use crate::{Result, declared, messages as general};

pub const SCOPE: &str = "acloud:surface";
pub const KEEPS_SCOPE: &str = "acloud:device-store";

const SOURCE: &str = "surface";
const TYPE_CHECKER: &str = "node_modules/typescript/bin/tsc";
const FINDS_STORE: &str = include_str!("surfaces/finds-store.cjs");
const DEFAULT_TYPES: &str = include_str!("../../../templates/surface/tsconfig.json");
const MAX_FILE_BYTES: u64 = 32 * 1024 * 1024;
const MAX_ALL_BYTES: u64 = 128 * 1024 * 1024;
const MAX_FILES: usize = 1_500;
const MAX_PATH: usize = 200;
const SERVED: [&str; 22] = [
    "js", "mjs", "wasm", "css", "json", "txt", "woff2", "woff", "ttf", "otf", "png", "jpg", "jpeg",
    "webp", "gif", "svg", "docx", "xlsx", "pptx", "pdf", "bin", "dat",
];

/// A file of the package and where it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub path: String,
    pub source: PathBuf,
    bytes: u64,
}

fn is_script(name: &str) -> bool {
    let stem = name
        .strip_suffix(".ts")
        .or_else(|| name.strip_suffix(".tsx"));
    stem.is_some_and(|stem| !stem.ends_with(".test") && !stem.ends_with(".d"))
}

fn has_scripts(project: &Project) -> bool {
    let entries = std::fs::read_dir(project.root.join(SOURCE));
    entries.is_ok_and(|entries| {
        entries
            .flatten()
            .any(|entry| entry.path().is_file() && is_script(&entry.file_name().to_string_lossy()))
    })
}

pub(crate) fn require_page(project: &Project) -> Result<()> {
    if has_scripts(project) {
        return Err(messages::no_page());
    }
    Ok(())
}

/// Whether the built page has surfaces.
pub fn are_drawn(project: &Project) -> Result<bool> {
    if !project.root.join("page").join("index.tsx").is_file() {
        return Ok(false);
    }
    let text = project.read(&project.output().join("page.json"))?;
    let page: Value = serde_json::from_str(&text).map_err(general::unreadable_build)?;
    Ok(page["surfaces"]
        .as_object()
        .is_some_and(|surfaces| !surfaces.is_empty()))
}

pub(crate) fn walk(folder: &Path, prefix: &str, found: &mut Vec<Asset>) -> Result<()> {
    let entries = std::fs::read_dir(folder).map_err(|e| general::file(folder, e))?;
    for entry in entries {
        let entry = entry.map_err(|e| general::file(folder, e))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let source = entry.path();
        let path = format!("{prefix}/{name}");
        let kind = entry.metadata().map_err(|e| general::file(&source, e))?;
        if kind.is_dir() {
            walk(&source, &path, found)?;
        } else {
            let bytes = std::fs::metadata(&source).map_err(|e| general::file(&source, e))?;
            found.push(Asset {
                path,
                source,
                bytes: bytes.len(),
            });
        }
    }
    Ok(())
}

fn is_served(path: &str) -> bool {
    let is_type = path
        .rsplit_once('.')
        .is_some_and(|(_, extension)| SERVED.contains(&extension));
    let is_plain = path
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b"._-/".contains(&byte));
    is_type && is_plain && path.len() <= MAX_PATH
}

fn shown(project: &Project, asset: &Asset) -> String {
    let path = asset.source.strip_prefix(&project.root);
    path.unwrap_or(&asset.source).display().to_string()
}

fn require_unique(project: &Project, found: &[Asset], listed: &[&str]) -> Result<()> {
    let mut taken: BTreeMap<&str, String> = listed
        .iter()
        .map(|file| (*file, format!("{file} of the listing")))
        .collect();
    for asset in found {
        let source = if asset.source.starts_with(project.output()) {
            format!(
                "the built script {}",
                asset.path.replacen("assets", SOURCE, 1)
            )
        } else {
            shown(project, asset)
        };
        if let Some(other) = taken.insert(&asset.path, source.clone()) {
            return Err(messages::same_name(&asset.path, &other, &source));
        }
    }
    Ok(())
}

/// The server counts the assets and the files the plugin reads together.
pub(crate) fn require_sizes(project: &Project, found: &[Asset]) -> Result<()> {
    for asset in found {
        if asset.bytes > MAX_FILE_BYTES {
            let file = shown(project, asset);
            return Err(messages::one_too_large(&file, asset.bytes, MAX_FILE_BYTES));
        }
    }
    let all = found.iter().map(|asset| asset.bytes).sum();
    if all > MAX_ALL_BYTES {
        return Err(messages::all_too_large(all, MAX_ALL_BYTES));
    }
    Ok(())
}

fn require_limits(project: &Project, found: &[Asset]) -> Result<()> {
    let is_refused = |asset: &&Asset| !is_served(asset.path.trim_start_matches("assets/"));
    if let Some(asset) = found.iter().find(is_refused) {
        return Err(messages::cannot_be_served(&shown(project, asset)));
    }
    require_sizes(project, found)?;
    if found.len() > MAX_FILES {
        return Err(messages::too_many(found.len(), MAX_FILES));
    }
    Ok(())
}

/// The built scripts and the files they load. `listed` are the files of the listing,
/// which are in the package under their own names.
pub fn assets(project: &Project, listed: &[&str]) -> Result<Vec<Asset>> {
    if !are_drawn(project)? {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    let sources = project.root.join(SOURCE).join("assets");
    for folder in [project.output().join("assets"), sources] {
        if folder.is_dir() {
            walk(&folder, "assets", &mut found)?;
        }
    }
    found.sort_by(|one, other| one.path.cmp(&other.path));
    require_unique(project, &found, listed)?;
    require_limits(project, &found)?;
    Ok(found)
}

/// The files a plugin brings in `surface/assets/`, which no build made.
pub fn brought(project: &Project) -> Result<Vec<PathBuf>> {
    let folder = project.root.join(SOURCE).join("assets");
    let mut found = Vec::new();
    if folder.is_dir() && are_drawn(project)? {
        walk(&folder, "assets", &mut found)?;
    }
    Ok(found.into_iter().map(|asset| asset.source).collect())
}

/// Checks the types of the scripts, with `surface/tsconfig.json` if there is one, and
/// that `plugin.toml` says whether they keep something on the device.
pub fn check(project: &Project) -> Result<()> {
    let keeps = declared::load(project)?
        .device
        .is_some_and(|device| device.keeps);
    if !are_drawn(project)? {
        return if keeps {
            Err(messages::keeps_unused())
        } else {
            Ok(())
        };
    }
    if !project.root.join(TYPE_CHECKER).is_file() {
        return Err(messages::no_type_checker());
    }
    let own = project.root.join(SOURCE).join("tsconfig.json");
    let settings = if own.is_file() {
        own
    } else {
        let path = project.output().join("surface.tsconfig.json");
        project.write(&path, DEFAULT_TYPES.as_bytes())?;
        path
    };
    let out = Command::new("node")
        .arg(TYPE_CHECKER)
        .args(["--noEmit", "--pretty", "false", "-p"])
        .arg(&settings)
        .current_dir(&project.root)
        .output()
        .map_err(|_| node_missing())?;
    if !out.status.success() {
        return Err(messages::wrong_types(&String::from_utf8_lossy(&out.stdout)));
    }
    match (store_use(project, &settings)?, keeps) {
        (Some(place), false) => Err(messages::keeps_unnamed(&place)),
        (None, true) => Err(messages::keeps_unused()),
        _ => Ok(()),
    }
}

/// Where a script first uses `surface.store`, by its type and not by its name.
fn store_use(project: &Project, settings: &Path) -> Result<Option<String>> {
    let out = Command::new("node")
        .args(["-e", FINDS_STORE, "--"])
        .arg(settings)
        .current_dir(&project.root)
        .output()
        .map_err(|_| node_missing())?;
    if !out.status.success() {
        let said = String::from_utf8_lossy(&out.stderr);
        return Err(general::unreadable_build(said.trim()));
    }
    let place = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    Ok((!place.is_empty()).then_some(place))
}

#[cfg(test)]
mod tests;
