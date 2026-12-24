//! `plugin.toml`: what an administrator reads before approving a plugin. Code
//! says the rest.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::listing::Translated;
use crate::messages::declared as messages;
use crate::openers::{Creates, Opens};
use crate::project::Project;
use crate::{Result, messages as general};

pub const FILE: &str = "plugin.toml";

#[derive(Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fetch {
    #[serde(default)]
    pub hosts: Vec<String>,
}

/// A path of the server the plugin answers. An administrator approves each one.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Serve {
    pub path: String,
    pub name: Translated,
    /// Where the path forwards to, instead of being answered by the plugin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect: Option<String>,
}

/// What WebDAV clients learn about the plugin before they call it.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dav {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub compliance: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub principal: Vec<Property>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Property {
    pub namespace: String,
    pub name: String,
    pub href: Vec<String>,
}

#[derive(Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declared {
    #[serde(default)]
    pub serves: Vec<Serve>,
    pub dav: Option<Dav>,
    #[serde(default)]
    pub fetch: Fetch,
    /// Name and the label an administrator sees.
    #[serde(default)]
    pub secrets: BTreeMap<String, String>,
    /// Kind and one text per language.
    #[serde(default)]
    pub notifications: BTreeMap<String, Translated>,
    /// The kinds of files the plugin opens.
    #[serde(default)]
    pub opens: Vec<Opens>,
    /// The kinds of files a person can make with it.
    #[serde(default)]
    pub creates: Vec<Creates>,
}

fn is_host(host: &str) -> bool {
    host.contains('.')
        && host.split('.').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}

fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 40
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

fn gaps(text: &str) -> BTreeSet<&str> {
    let after = text.split('{').skip(1);
    after
        .filter_map(|part| part.split_once('}').map(|(gap, _)| gap))
        .collect()
}

fn check_texts(kind: &str, texts: &Translated) -> Result<()> {
    let english = texts.get("en").ok_or_else(|| messages::no_english(kind))?;
    let other = texts.iter().find(|(_, text)| gaps(text) != gaps(english));
    other.map_or(Ok(()), |(language, _)| {
        Err(messages::gaps_differ(kind, language))
    })
}

impl Declared {
    fn check(&self) -> Result<()> {
        if let Some(host) = self.fetch.hosts.iter().find(|host| !is_host(host)) {
            return Err(messages::bad_host(host));
        }
        for (name, label) in &self.secrets {
            if !is_name(name) || label.trim().is_empty() {
                return Err(messages::bad_entry("secret", name));
            }
        }
        for (kind, texts) in &self.notifications {
            if !is_name(kind) || texts.values().any(|text| text.trim().is_empty()) {
                return Err(messages::bad_entry("notification", kind));
            }
            check_texts(kind, texts)?;
        }
        Ok(())
    }

    /// Compares the paths with whether the built plugin answers any.
    pub fn compare_served(&self, exports: &[String]) -> Result<()> {
        let answers = exports
            .iter()
            .any(|name| name.starts_with("acloud:serve/handler@"));
        let asks = self.serves.iter().any(|one| one.redirect.is_none());
        if answers && !asks {
            return Err(messages::not_named("answers programs", "[[serves]]"));
        }
        if asks && !answers {
            return Err(messages::not_used("[[serves]]", "has a function marked serve"));
        }
        Ok(())
    }

    /// Compares what is named here with what the built plugin calls.
    pub fn compare(&self, imports: &[String]) -> Result<()> {
        let uses = |interface: &str| {
            let wanted = format!("acloud:platform/{interface}@");
            imports.iter().any(|name| name.starts_with(&wanted))
        };
        let hosts = !self.fetch.hosts.is_empty();
        let secrets = !self.secrets.is_empty();
        let notifications = !self.notifications.is_empty();
        let fetches = uses("http-client");
        if fetches && !hosts {
            return Err(messages::not_named("calls fetch", "[fetch] hosts"));
        }
        if hosts && !fetches {
            return Err(messages::not_used("[fetch] hosts", "calls fetch"));
        }
        if uses("secrets") && !secrets {
            return Err(messages::not_named("uses secrets", "[secrets]"));
        }
        if secrets && !uses("secrets") && !fetches {
            return Err(messages::not_used("[secrets]", "uses a secret"));
        }
        if uses("notifications") && !notifications {
            return Err(messages::not_named(
                "sends notifications",
                "[notifications.<kind>]",
            ));
        }
        if notifications && !uses("notifications") {
            return Err(messages::not_used("[notifications]", "sends one"));
        }
        Ok(())
    }
}

/// Reads `plugin.toml`. A plugin that calls nothing of this needs none.
pub fn load(project: &Project) -> Result<Declared> {
    let path = project.root.join(FILE);
    if !path.exists() {
        return Ok(Declared::default());
    }
    let text = std::fs::read_to_string(&path).map_err(|error| general::file(&path, error))?;
    let declared: Declared =
        toml::from_str(&text).map_err(|error| messages::unreadable(error.message()))?;
    declared.check()?;
    Ok(declared)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn declared(text: &str) -> Result<Declared> {
        let found: Declared =
            toml::from_str(text).map_err(|error| messages::unreadable(error.message()))?;
        found.check()?;
        Ok(found)
    }

    fn imports(names: &[&str]) -> Vec<String> {
        let full = |name: &&str| format!("acloud:platform/{name}@1.0.0");
        names.iter().map(full).collect()
    }

    fn problem(outcome: Result<()>) -> String {
        outcome.err().map(|found| found.problem).unwrap_or_default()
    }

    #[test]
    fn what_the_code_calls_has_to_be_named() -> Result<()> {
        let nothing = Declared::default();

        for (call, section) in [
            ("http-client", "[fetch] hosts"),
            ("secrets", "[secrets]"),
            ("notifications", "[notifications.<kind>]"),
        ] {
            assert!(problem(nothing.compare(&imports(&[call]))).contains(section));
        }
        nothing.compare(&imports(&["sql"]))
    }

    #[test]
    fn what_is_named_has_to_be_called() -> Result<()> {
        let hosts = declared("[fetch]\nhosts = [\"api.example.org\"]")?;
        let secret = declared("[secrets]\ntoken = \"Token\"")?;
        let told = declared("[notifications.done]\nen = \"Done\"")?;

        for found in [&hosts, &secret, &told] {
            assert!(problem(found.compare(&[])).contains("never"));
        }
        hosts.compare(&imports(&["http-client"]))
    }

    #[test]
    fn texts_and_hosts_are_checked() {
        for (text, expected) in [
            ("[fetch]\nhosts = [\"https://example.org\"]", "host name"),
            ("[secrets]\ntoken = \" \"", "secret"),
            ("[notifications.done]\nde = \"Fertig\"", "English"),
            (
                "[notifications.done]\nen = \"{title} is done\"\nde = \"Fertig\"",
                "gaps",
            ),
            ("[fetch]\nhost = []", "plugin.toml"),
        ] {
            let found = problem(declared(text).map(drop));
            assert!(found.contains(expected), "{text}: {found}");
        }
    }
}
