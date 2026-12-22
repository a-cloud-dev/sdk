//! The events a plugin publishes: what `acloud add` and the store read about
//! them, what a new version must keep, and which subscriptions exist.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::facts::{Facts, Published, Subscription};
use crate::messages::events as messages;
use crate::project::{Project, valid_name};
use crate::{Result, messages as general};

pub const FILE: &str = "events.toml";
pub const PLATFORM: &str = "platform";
const PLATFORM_EVENTS: [&str; 2] = ["person.removed", "group.removed"];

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

/// Where `acloud add` keeps the description of a dependency.
pub fn pinned(root: &Path, plugin: &str) -> std::path::PathBuf {
    root.join("deps").join(format!("{plugin}.{FILE}"))
}

fn major(version: &str) -> u64 {
    version
        .split('.')
        .next()
        .and_then(|part| part.parse().ok())
        .unwrap_or_default()
}

/// Fails if a plugin that listens to `released` would hear less from `now`.
pub fn require_kept(released: &str, project: &Project, now: Option<&str>) -> Result<()> {
    let before = parse(released, &project.name)?;
    if major(&project.version) > major(&before.version) {
        return Ok(());
    }
    let now = match now {
        Some(text) => parse(text, &project.name)?.events,
        None => Vec::new(),
    };
    let broken: Vec<String> = before
        .events
        .iter()
        .filter_map(|old| match now.iter().find(|new| new.name == old.name) {
            None => Some(format!("the event {} was removed", old.name)),
            Some(new) if new.subject != old.subject => Some(format!(
                "the event {} is now about {}, not {}",
                old.name, new.subject, old.subject
            )),
            Some(_) => None,
        })
        .collect();
    if broken.is_empty() {
        Ok(())
    } else {
        Err(messages::no_longer_heard(&broken, major(&before.version)))
    }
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
