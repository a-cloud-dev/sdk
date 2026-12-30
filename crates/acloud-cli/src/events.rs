//! The events a plugin publishes: what `acloud-plugin add` and the store read about
//! them, what a new version must keep, and which subscriptions exist.

use std::path::Path;

use acloud::events::platform;
pub use acloud_peers::Description;

use crate::facts::{Facts, Published, Subscription};
use crate::messages::events as messages;
use crate::project::Project;
use crate::{Result, messages as general};

pub const FILE: &str = "events.toml";
pub const PLATFORM: &str = "platform";
const PERSON_REMOVED: &str = platform::PERSON_REMOVED.name();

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
    acloud_peers::description(text, plugin).ok_or_else(|| messages::unreadable(plugin))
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
        return Ok(Some(
            platform::NAMES
                .iter()
                .map(|name| (*name).to_owned())
                .collect(),
        ));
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
    let hears = |name: &str| {
        let mut all = facts.subscriptions.iter();
        all.any(|one| one.source == PLATFORM && one.name == name)
    };
    if platform::DECISIONS.iter().any(|name| hears(name)) && !hears(PERSON_REMOVED) {
        return Err(messages::decisions_without_a_farewell());
    }
    Ok(())
}
