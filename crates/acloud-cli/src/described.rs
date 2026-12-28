//! `[settings.<name>]` in `plugin.toml`: what an administrator reads beside a
//! setting the code declares with `#[derive(Settings)]`.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::facts::Setting;
use crate::listing::Translated;
use crate::messages::declared as messages;
use crate::{Failure, Result};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    /// What the plugin reads.
    pub value: String,
    /// What the administrator reads.
    pub name: Translated,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Described {
    /// What the setting is called. English is needed.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub name: Translated,
    /// What an administrator should know to fill it in.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub hint: Translated,
    /// A value as it may look.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub example: Translated,
    /// Whether the plugin is of no use until it is entered.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub required: bool,
    /// The values to choose from, in the order they are shown.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<Choice>,
}

fn is_text(texts: &Translated) -> bool {
    texts.contains_key("en") && texts.values().all(|text| !text.trim().is_empty())
}

impl Described {
    fn fault(&self) -> Option<&'static str> {
        let optional = [&self.hint, &self.example];
        let mut values = BTreeSet::new();
        if !is_text(&self.name) {
            return Some("needs a name in English: name = { en = \"...\" }");
        }
        if optional.iter().any(|one| !one.is_empty() && !is_text(one)) {
            return Some("has a hint or an example without English");
        }
        if self.choices.iter().any(|one| !is_text(&one.name)) {
            return Some("has a choice without an English name");
        }
        if self.choices.iter().any(|one| !values.insert(&one.value)) {
            return Some("has the same choice twice");
        }
        None
    }

    fn mismatch(&self, declared: &Setting) -> Option<&'static str> {
        if self.choices.is_empty() {
            return None;
        }
        if declared.kind != "text" {
            return Some("has choices, which only a String can have");
        }
        let offered = |value: &String| self.choices.iter().any(|one| one.value == *value);
        let default = declared.default.as_ref().filter(|text| !text.is_empty());
        default
            .is_some_and(|value| !offered(value))
            .then_some("has a default that is none of its choices")
    }
}

pub(crate) fn check(all: &BTreeMap<String, Described>) -> Result<()> {
    let faults = all
        .iter()
        .filter_map(|(name, one)| Some((name, one.fault()?)));
    first(faults)
}

/// Compares what is described with the settings the built plugin declares.
pub(crate) fn compare(
    all: &BTreeMap<String, Described>,
    declared: &BTreeMap<String, Setting>,
) -> Result<()> {
    let faults = all.iter().filter_map(|(name, one)| {
        let fault = match declared.get(name) {
            Some(setting) => one.mismatch(setting)?,
            None => "is no field of a struct with #[derive(Settings)]",
        };
        Some((name, fault))
    });
    first(faults)
}

fn first<'a>(mut faults: impl Iterator<Item = (&'a String, &'static str)>) -> Result<()> {
    let found: Option<Failure> = faults
        .next()
        .map(|(name, fault)| messages::setting(name, fault));
    found.map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn described(text: &str) -> BTreeMap<String, Described> {
        toml::from_str(text).unwrap_or_default()
    }

    fn declared(kind: &str, default: Option<&str>) -> BTreeMap<String, Setting> {
        let setting = Setting {
            name: "view".to_owned(),
            kind: kind.to_owned(),
            default: default.map(str::to_owned),
            required: false,
        };
        BTreeMap::from([("view".to_owned(), setting)])
    }

    fn problem(outcome: Result<()>) -> String {
        outcome.err().map(|found| found.problem).unwrap_or_default()
    }

    const VIEW: &str = "[view]\nname = { en = \"View\" }\nchoices = [{ value = \"week\", name = { en = \"Week\" } }]";

    #[test]
    fn texts_need_english_and_choices_differ() {
        for (text, expected) in [
            ("[view]\nrequired = true", "a name in English"),
            ("[view]\nname = { de = \"Ansicht\" }", "a name in English"),
            (
                "[view]\nname = { en = \"View\" }\nhint = { de = \"So\" }",
                "hint",
            ),
            (
                "[view]\nname = { en = \"View\" }\nchoices = [{ value = \"a\", name = { en = \"A\" } }, { value = \"a\", name = { en = \"B\" } }]",
                "twice",
            ),
        ] {
            let found = problem(check(&described(text)));
            assert!(found.contains(expected), "{text}: {found}");
        }
        assert!(check(&described(VIEW)).is_ok());
    }

    #[test]
    fn what_is_described_has_to_be_declared_and_to_fit() {
        let view = described(VIEW);

        assert_eq!(view.len(), 1);
        assert!(problem(compare(&view, &BTreeMap::new())).contains("Settings"));
        assert!(problem(compare(&view, &declared("integer", None))).contains("String"));
        assert!(problem(compare(&view, &declared("text", Some("day")))).contains("default"));
        assert!(compare(&view, &declared("text", Some("week"))).is_ok());
        assert!(compare(&view, &declared("text", Some(""))).is_ok());
    }
}
