use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::keys::{self, Signer};
use crate::listing::Listing;
use crate::manifest::Manifest;
use crate::{Result, messages};

pub struct Artwork {
    pub path: String,
    pub bytes: Vec<u8>,
}

pub struct Entry {
    pub value: Value,
    pub artwork: Vec<Artwork>,
}

fn media_type(path: &str) -> &'static str {
    match path.rsplit_once('.').map(|(_, extension)| extension) {
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        _ => "video/mp4",
    }
}

fn manifest_of(files: &BTreeMap<String, Vec<u8>>) -> Result<Manifest> {
    let text = files.get("manifest.toml").map(Vec::as_slice);
    let text = std::str::from_utf8(text.unwrap_or_default()).map_err(messages::unreadable_build)?;
    toml::from_str(text).map_err(messages::unreadable_build)
}

fn declared(manifest: &Manifest) -> Vec<&str> {
    let mut paths = vec![manifest.icon.as_str()];
    paths.extend(manifest.screenshots.iter().map(|shot| shot.file.as_str()));
    paths.extend(manifest.video.as_deref());
    paths
}

fn artwork(manifest: &Manifest, files: &BTreeMap<String, Vec<u8>>) -> Vec<Artwork> {
    declared(manifest)
        .into_iter()
        .filter_map(|path| {
            files.get(path).map(|bytes| Artwork {
                path: path.to_owned(),
                bytes: bytes.clone(),
            })
        })
        .collect()
}

pub fn listing_of(manifest: &Manifest) -> Listing {
    Listing {
        category: manifest.category.clone(),
        icon: manifest.icon.clone(),
        video: manifest.video.clone(),
        names: manifest.names.clone(),
        summaries: manifest.summaries.clone(),
        descriptions: manifest.descriptions.clone(),
        screenshots: manifest.screenshots.clone(),
        changelog: manifest.changelog.clone(),
    }
}

/// The entry of a package that holds these files.
pub fn entry(
    package: &[u8],
    files: &BTreeMap<String, Vec<u8>>,
    signer: &Signer,
    download: &str,
) -> Result<Entry> {
    let manifest = manifest_of(files)?;
    let art = artwork(&manifest, files);
    let described: Vec<Value> = art
        .iter()
        .map(|file| {
            json!({
                "path": file.path,
                "sha256": keys::sha256(&file.bytes),
                "size": file.bytes.len(),
                "type": media_type(&file.path),
            })
        })
        .collect();
    let value = json!({
        "id": manifest.id,
        "name": manifest.name,
        "version": manifest.version,
        "description": manifest.description,
        "author": manifest.author,
        "category": manifest.category,
        "runtime": manifest.runtime,
        "minAcloud": manifest.min_acloud,
        "scopes": manifest.capabilities.scopes,
        "httpHosts": manifest.capabilities.http,
        "ports": manifest.ports,
        "connects": manifest.connects,
        "lookups": manifest.lookups,
        "events": manifest.events,
        "names": manifest.names,
        "summaries": manifest.summaries,
        "descriptions": manifest.descriptions,
        "icon": manifest.icon,
        "video": manifest.video,
        "screenshots": manifest.screenshots,
        "changelog": manifest.changelog,
        "artwork": described,
        "downloadUrl": download,
        "sha256": keys::sha256(package),
        "signatureEd25519": signer.sign(package),
    });
    Ok(Entry {
        value,
        artwork: art,
    })
}

pub fn document(packages: &[Value], signer: &Signer) -> Result<String> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let index = json!({
        "version": 1,
        "name": "Plugins",
        "generated_at": now,
        "public_key_ed25519": signer.public(),
        "packages": packages,
        "highlighted": null,
    });
    serde_json::to_string_pretty(&index).map_err(messages::unreadable_build)
}
