//! The events a plugin publishes: what `acloud-plugin add` and the store read about
//! them, what a new version must keep, and which subscriptions exist.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::facts::{Facts, Published, Subscription};
use crate::messages::events as messages;
use crate::project::{Project, valid_name};
use crate::{Result, messages as general};

pub const FILE: &str = "events.toml";
pub const PLATFORM: &str = "platform";
const PLATFORM_EVENTS: [&str; 9] = [
    "person.removed",
    "group.removed",
    "file.changed",
    "file.removed",
    "folder.withdrawn",
    "mail.changed",
    "chat.changed",
    "collection.changed",
    "collection.alarm",
];

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Description {
    pub plugin: String,
    pub version: String,
    #[serde(default)]
    pub events: Vec<Published>,
}

fn is_word(text: &str, others: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_lowercase())
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || others.contains(c))
}

/// The description comes from another author and ends up in code.
fn is_sound(event: &Published) -> bool {
    is_word(&event.name, "-")
        && is_word(&event.subject, "-_")
        && !event.text.chars().any(char::is_control)
}

/// What the plugin publishes, if anything, as the text of [`FILE`].
pub fn describe(project: &Project, facts: &Facts) -> Result<Option<String>> {
    if facts.events.is_empty() {
        return Ok(None);
    }
    let description = Description {
        plugin: project.name.clone(),
        version: project.version.clone(),
        events: facts.events.values().cloned().collect(),
    };
    toml::to_string(&description)
        .map(Some)
        .map_err(general::unreadable_build)
}

pub fn parse(text: &str, plugin: &str) -> Result<Description> {
    let found: Description = toml::from_str(text).map_err(|_| messages::unreadable(plugin))?;
    let sound = found.plugin == plugin
        && valid_name(plugin)
        && !found.version.chars().any(char::is_control)
        && found.events.iter().all(is_sound);
    if sound {
        Ok(found)
    } else {
        Err(messages::unreadable(plugin))
    }
}

/// Where `acloud-plugin add` keeps the description of a dependency.
pub fn pinned(root: &Path, plugin: &str) -> std::path::PathBuf {
    root.join("deps").join(format!("{plugin}.{FILE}"))
}

/// What of `before` a listener no longer hears in `now`.
pub fn lost(before: &[Published], now: &[Published]) -> Vec<String> {
    before
        .iter()
        .filter_map(|old| match now.iter().find(|new| new.name == old.name) {
            None => Some(format!("the event {} was removed", old.name)),
            Some(new) if new.subject != old.subject => Some(format!(
                "the event {} is now about {}, not {}",
                old.name, new.subject, old.subject
            )),
            Some(_) => None,
        })
        .collect()
}

/// The events of `source`, if this plugin can know them.
fn known(project: &Project, facts: &Facts, source: &str) -> Result<Option<Vec<String>>> {
    if source == PLATFORM {
        return Ok(Some(PLATFORM_EVENTS.map(str::to_owned).to_vec()));
    }
    if source == project.name {
        return Ok(Some(facts.events.keys().cloned().collect()));
    }
    let file = pinned(&project.root, source);
    if !file.is_file() {
        let added = project.root.join("deps").join(format!("{source}.wit"));
        return Ok(added.is_file().then(Vec::new));
    }
    let description = parse(&project.read(&file)?, source)?;
    Ok(Some(
        description.events.into_iter().map(|e| e.name).collect(),
    ))
}

/// Every subscription to a plugin that was added must name one of its events.
pub(crate) fn require_known(project: &Project, facts: &Facts) -> Result<()> {
    for Subscription { source, name } in &facts.subscriptions {
        if known(project, facts, source)?.is_some_and(|events| !events.contains(name)) {
            return Err(messages::not_published(source, name));
        }
    }
    Ok(())
}
