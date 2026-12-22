//! What the app catalog shows about a plugin: `listing.toml` and the files it names.

mod media;
mod picture;
mod texts;

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::project::Project;
use crate::{Result, messages};

pub const FILE: &str = "listing.toml";
const MAX_SCREENSHOTS: usize = 8;

/// A text in several languages, keyed by codes such as `en` or `de`.
pub type Translated = BTreeMap<String, String>;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Screenshot {
    pub file: String,
    pub alt: Translated,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    pub version: String,
    pub date: String,
    pub entries: BTreeMap<String, Vec<String>>,
}

/// The content of `listing.toml`. The manifest repeats these names unchanged.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Listing {
    pub category: String,
    pub icon: String,
    pub video: Option<String>,
    pub names: Translated,
    pub summaries: Translated,
    pub descriptions: Translated,
    #[serde(default)]
    pub screenshots: Vec<Screenshot>,
    pub changelog: Vec<Change>,
}

impl Listing {
    /// The files that are shown, as paths inside the plugin folder.
    pub fn files(&self) -> Vec<&str> {
        let mut files = vec![self.icon.as_str()];
        files.extend(self.screenshots.iter().map(|shot| shot.file.as_str()));
        files.extend(self.video.as_deref());
        files.sort_unstable();
        files.dedup();
        files
    }
}

fn check_files(project: &Project, listing: &Listing) -> Result<()> {
    if listing.screenshots.len() > MAX_SCREENSHOTS {
        return Err(messages::too_many_screenshots(MAX_SCREENSHOTS));
    }
    media::icon(project, &listing.icon)?;
    for shot in &listing.screenshots {
        media::screenshot(project, &shot.file)?;
    }
    if let Some(video) = &listing.video {
        media::video(project, video)?;
    }
    Ok(())
}

/// Reads `listing.toml` and checks its texts and files.
pub fn load(project: &Project) -> Result<Listing> {
    let path: PathBuf = project.root.join(FILE);
    if !path.is_file() {
        return Err(messages::listing_missing());
    }
    let listing: Listing = toml::from_str(&project.read(&path)?)
        .map_err(|error| messages::listing_unreadable(error.message()))?;
    texts::check(&listing, &project.version)?;
    check_files(project, &listing)?;
    Ok(listing)
}

#[cfg(test)]
mod tests;
