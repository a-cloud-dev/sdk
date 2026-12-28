//! `[connects.<name>]` and `[lookups]` in `plugin.toml`: which servers on the
//! internet the running part reaches, and whether it asks for their names.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use wit_parser::WorldItem;

use crate::Result;
use crate::build::{Built, decoded};
use crate::declared::{Declared, check_texts, is_host, is_name};
use crate::listing::Translated;
use crate::messages::declared as messages;

const CONNECTIONS: &str = "acloud:service/connections@";
const MOST: usize = 16;
const MOST_PORTS: usize = 16;
const MOST_HOSTS: usize = 32;
const ANY: &str = "any";

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Hosts {
    /// The word `any`.
    Any(String),
    These(Vec<String>),
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Connects {
    /// The ports it connects to, at most 16.
    pub ports: Vec<u16>,
    /// Names of servers, `*.` before a name for all below it, or `any`.
    pub hosts: Hosts,
    /// Why the plugin needs it, one text per language.
    pub why: Translated,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lookups {
    /// Why the plugin needs it, one text per language.
    pub why: Translated,
}

fn are_some<T: Ord>(found: &[T], most: usize) -> bool {
    let different: BTreeSet<&T> = found.iter().collect();
    (1..=most).contains(&found.len()) && different.len() == found.len()
}

impl Hosts {
    fn check(&self) -> bool {
        match self {
            Self::Any(word) => word == ANY,
            Self::These(all) => {
                let is_pattern = |host: &String| is_host(host.strip_prefix("*.").unwrap_or(host));
                are_some(all, MOST_HOSTS) && all.iter().all(is_pattern)
            }
        }
    }
}

pub(crate) fn check(
    connects: &BTreeMap<String, Connects>,
    lookups: Option<&Lookups>,
) -> Result<()> {
    if connects.len() > MOST {
        return Err(messages::too_many_connects(MOST));
    }
    for (name, one) in connects {
        let are_ports = are_some(&one.ports, MOST_PORTS) && !one.ports.contains(&0);
        if !is_name(name) || !are_ports || !one.hosts.check() {
            return Err(messages::bad_connects(name));
        }
        check_why("connects", name, &one.why)?;
    }
    lookups.map_or(Ok(()), |found| check_why("lookups", "lookups", &found.why))
}

fn check_why(section: &str, name: &str, why: &Translated) -> Result<()> {
    if why.values().any(|text| text.trim().is_empty()) {
        return Err(messages::bad_entry(section, name));
    }
    check_texts(name, why)
}

/// The functions of the running part's interface that a built plugin calls.
fn called(component: &[u8]) -> Result<BTreeSet<String>> {
    let (resolve, world) = decoded(component)?;
    let mut names = BTreeSet::new();
    for (_, item) in &resolve.worlds[world].imports {
        let WorldItem::Interface { id, .. } = item else {
            continue;
        };
        if resolve
            .id_of(*id)
            .is_some_and(|name| name.starts_with(CONNECTIONS))
        {
            names.extend(resolve.interfaces[*id].functions.keys().cloned());
        }
    }
    Ok(names)
}

/// Compares the sections with what the built plugin calls.
pub(crate) fn compare(declared: &Declared, built: &Built) -> Result<()> {
    let called = called(&built.component)?;
    matches(declared, &called)
}

fn matches(declared: &Declared, called: &BTreeSet<String>) -> Result<()> {
    let sides = [
        (
            called.contains("connect"),
            !declared.connects.is_empty(),
            "[connects.<name>]",
            "connects to a server",
        ),
        (
            called.contains("look-up"),
            declared.lookups.is_some(),
            "[lookups]",
            "looks up names",
        ),
    ];
    for (is_called, is_named, section, does) in sides {
        if is_called && !is_named {
            return Err(messages::not_named(does, section));
        }
        if is_named && !is_called {
            return Err(messages::not_used(section, does));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHY: &str = "why = { en = \"Delivers\" }";

    fn read(text: &str) -> Result<Declared> {
        let found: Declared =
            toml::from_str(text).map_err(|error| messages::unreadable(error.message()))?;
        check(&found.connects, found.lookups.as_ref())?;
        Ok(found)
    }

    fn calls(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn servers_are_named_by_port_and_pattern() -> Result<()> {
        read(&format!(
            "[connects.a]\nports = [25]\nhosts = \"any\"\n{WHY}"
        ))?;
        let hosts = "[\"example.org\", \"*.example.org\"]";
        read(&format!(
            "[connects.a]\nports = [465, 587]\nhosts = {hosts}\n{WHY}"
        ))?;
        for (ports, hosts) in [
            ("[]", "\"any\""),
            ("[0]", "\"any\""),
            ("[25, 25]", "\"any\""),
            ("[25]", "\"all\""),
            ("[25]", "[]"),
            ("[25]", "[\"localhost\"]"),
            ("[25]", "[\"*\"]"),
            ("[25]", "[\"a.*.org\"]"),
        ] {
            let text = format!("[connects.a]\nports = {ports}\nhosts = {hosts}\n{WHY}");
            assert!(read(&text).is_err(), "{text}");
        }
        assert!(read("[lookups]\nwhy = { de = \"Findet\" }").is_err());
        Ok(())
    }

    #[test]
    fn code_and_plugin_toml_name_the_same() -> Result<()> {
        let both = read(&format!(
            "[lookups]\n{WHY}\n[connects.a]\nports = [25]\nhosts = \"any\"\n{WHY}"
        ))?;
        let none = Declared::default();

        matches(&both, &calls(&["wait", "connect", "look-up"]))?;
        matches(&none, &calls(&["wait"]))?;
        assert!(matches(&none, &calls(&["connect"])).is_err());
        assert!(matches(&none, &calls(&["look-up"])).is_err());
        assert!(matches(&both, &calls(&["connect"])).is_err());
        assert!(matches(&both, &calls(&["look-up"])).is_err());
        Ok(())
    }
}
