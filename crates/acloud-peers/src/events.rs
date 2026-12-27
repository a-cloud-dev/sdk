//! What a plugin says it publishes. It comes from another author.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// An event the plugin publishes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Published {
    pub name: String,
    /// The kind of thing it is about.
    pub subject: String,
    /// One sentence about what happened, for each language.
    pub text: BTreeMap<String, String>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Description {
    pub plugin: String,
    pub version: String,
    #[serde(default)]
    pub events: Vec<Published>,
}

/// Whether this can be the name of a plugin.
pub fn valid_name(name: &str) -> bool {
    name.len() <= 40
        && name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.split('-').all(|word| {
            word.starts_with(|c: char| c.is_ascii_lowercase())
                && word
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

fn is_word(text: &str, others: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_lowercase())
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || others.contains(c))
}

/// The description ends up in code.
fn is_sound(event: &Published) -> bool {
    is_word(&event.name, "-")
        && is_word(&event.subject, "-_")
        && event.text.contains_key("en")
        && !event
            .text
            .values()
            .any(|text| text.chars().any(char::is_control))
}

/// Reads the description of the events of `plugin`, if it can be trusted to
/// become code.
pub fn description(text: &str, plugin: &str) -> Option<Description> {
    let found: Description = toml::from_str(text).ok()?;
    let sound = found.plugin == plugin
        && valid_name(plugin)
        && !found.version.chars().any(char::is_control)
        && found.events.iter().all(is_sound);
    sound.then_some(found)
}
