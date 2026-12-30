//! `plugin.toml`: what an administrator reads before approving a plugin. Code
//! says the rest.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::begins::Begins;
use crate::described::{self, Described};
use crate::facts::Setting;
use crate::listing::Translated;
use crate::messages::declared as messages;
use crate::openers::{Creates, Opens};
use crate::outgoing::{self, Connects, Lookups};
use crate::project::Project;
use crate::reads_all::ReadsAll;
use crate::{Result, messages as general, package_files};

pub const FILE: &str = "plugin.toml";

/// Servers the plugin may call.
#[derive(Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fetch {
    /// Names of the servers, without `https://`.
    #[serde(default)]
    pub hosts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Signature {
    /// `hmac-sha256`, `timestamped-hmac-sha256`, `jwt-hs256` or `token`.
    pub scheme: String,
    /// The header that carries the signature.
    pub header: String,
    /// What stands before the signature in the header, such as `sha256=`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// For `jwt-hs256`: the claim with the checksum of the body, if it is not `sha256`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim: Option<String>,
}

const SCHEMES: [&str; 4] = [
    "hmac-sha256",
    "timestamped-hmac-sha256",
    "jwt-hs256",
    "token",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Webhook {
    /// What the administrator reads beside the address.
    pub title: Translated,
    /// How a report proves where it comes from.
    pub signature: Signature,
    /// `deliver` for a sender whose reports can be equal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeats: Option<String>,
}

/// A path of the server the plugin answers. An administrator approves each one.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Serve {
    /// The path, or the beginning of all paths below it.
    pub path: String,
    /// What the administrator reads when approving it.
    pub name: Translated,
    /// Where the path forwards to, instead of being answered by the plugin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect: Option<String>,
    /// Whether programs are told that the path answers `POST`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub post: bool,
}

/// What WebDAV clients learn about the plugin before they call it.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dav {
    /// What the plugin adds to the `DAV` header.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub compliance: Vec<String>,
    /// Properties that lead a client from the account to the data of the plugin.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub principal: Vec<Property>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Server {
    /// Why the plugin needs it, one text per language.
    pub why: Translated,
    /// Whether the administrator may enter several.
    #[serde(default)]
    pub many: bool,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum OwnKey {
    #[serde(rename = "rsa-sha256")]
    RsaSha256,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Signing {
    /// Set if a.cloud makes the key. Without it the administrator types one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<OwnKey>,
    /// What the passes it signs are for, one text per language.
    pub why: Translated,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Property {
    /// The XML namespace of the property.
    pub namespace: String,
    /// The name of the property.
    pub name: String,
    /// The addresses it holds. `{user}` is replaced by the account.
    pub href: Vec<String>,
}

/// What a script in `surface/` does on the device of a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Device {
    /// Whether it keeps data there with `surface.store`.
    pub keeps: bool,
}

#[derive(Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declared {
    /// The folder with files the plugin brings and reads.
    pub package_files: Option<String>,
    pub device: Option<Device>,
    #[serde(default)]
    pub serves: Vec<Serve>,
    pub dav: Option<Dav>,
    #[serde(default)]
    pub fetch: Fetch,
    /// What an administrator reads beside each setting.
    #[serde(default)]
    pub settings: BTreeMap<String, Described>,
    /// Servers the administrator enters an address for.
    #[serde(default)]
    pub servers: BTreeMap<String, Server>,
    /// Addresses at which other services report.
    #[serde(default)]
    pub webhooks: BTreeMap<String, Webhook>,
    /// Name and the label an administrator sees.
    #[serde(default)]
    pub secrets: BTreeMap<String, String>,
    /// Keys that sign and are never sent.
    #[serde(default)]
    pub signing: BTreeMap<String, Signing>,
    /// Kind and one text per language.
    #[serde(default)]
    pub notifications: BTreeMap<String, Translated>,
    /// Servers on the internet the running part connects to.
    #[serde(default)]
    pub connects: BTreeMap<String, Connects>,
    /// Whether the running part looks up names on the internet.
    pub lookups: Option<Lookups>,
    /// The kinds of files the plugin opens.
    #[serde(default)]
    pub opens: Vec<Opens>,
    /// The kinds of files a person can make with it.
    #[serde(default)]
    pub creates: Vec<Creates>,
    /// What can begin in the plugin with values of another app.
    #[serde(default)]
    pub begins: Vec<Begins>,
    /// The kinds of all of a person's files it asks to read.
    #[serde(default)]
    pub reads_all: Vec<ReadsAll>,
}

pub(crate) fn is_host(host: &str) -> bool {
    host.contains('.')
        && host.split('.').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}

pub(crate) fn is_name(name: &str) -> bool {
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

pub(crate) fn check_texts(kind: &str, texts: &Translated) -> Result<()> {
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
        if let Some(folder) = &self.package_files
            && !package_files::is_folder(folder)
        {
            return Err(messages::bad_folder(folder));
        }
        described::check(&self.settings)?;
        for (name, label) in &self.secrets {
            if !is_name(name) || label.trim().is_empty() {
                return Err(messages::bad_entry("secret", name));
            }
        }
        for (name, key) in &self.signing {
            let is_blank = key.why.values().any(|text| text.trim().is_empty());
            if !is_name(name) || is_blank || self.secrets.contains_key(name) {
                return Err(messages::bad_entry("signing", name));
            }
            check_texts(name, &key.why)?;
        }
        for (name, server) in &self.servers {
            if !is_name(name) || server.why.values().any(|text| text.trim().is_empty()) {
                return Err(messages::bad_entry("server", name));
            }
            check_texts(name, &server.why)?;
        }
        for (name, hook) in &self.webhooks {
            let scheme = hook.signature.scheme.as_str();
            let repeats = hook.repeats.as_deref();
            if !is_name(name)
                || !SCHEMES.contains(&scheme)
                || hook.signature.header.is_empty()
                || repeats.is_some_and(|found| found != "deliver")
            {
                return Err(messages::bad_entry("webhook", name));
            }
            check_texts(name, &hook.title)?;
        }
        for (kind, texts) in &self.notifications {
            if !is_name(kind) || texts.values().any(|text| text.trim().is_empty()) {
                return Err(messages::bad_entry("notification", kind));
            }
            check_texts(kind, texts)?;
        }
        outgoing::check(&self.connects, self.lookups.as_ref())
    }

    /// Compares the described settings with those the code declares.
    pub fn compare_settings(&self, declared: &BTreeMap<String, Setting>) -> Result<()> {
        described::compare(&self.settings, declared)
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
            return Err(messages::not_used(
                "[[serves]]",
                "has a function marked serve",
            ));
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
        let servers = !self.servers.is_empty();
        let fetches = uses("http-client");
        if fetches && !hosts && !servers {
            return Err(messages::not_named("calls fetch", "[fetch] hosts"));
        }
        if uses("servers") && !servers {
            return Err(messages::not_named("asks for servers", "[servers.<name>]"));
        }
        if servers && !uses("servers") {
            return Err(messages::not_used("[servers]", "lists them"));
        }
        if hosts && !fetches {
            return Err(messages::not_used("[fetch] hosts", "calls fetch"));
        }
        let brings = self.package_files.is_some();
        if uses("package-files") && !brings {
            let section = "package_files = \"data\"";
            return Err(messages::not_named("reads files it brings", section));
        }
        if brings && !uses("package-files") {
            return Err(messages::not_used("package_files", "reads one"));
        }
        let webhooks = !self.webhooks.is_empty();
        if uses("webhooks") && !webhooks {
            return Err(messages::not_named("opens webhooks", "[webhooks.<name>]"));
        }
        if webhooks && !uses("webhooks") {
            return Err(messages::not_used("[webhooks]", "opens one"));
        }
        let signing = !self.signing.is_empty();
        if uses("secrets") && !secrets && !signing && self.connects.is_empty() {
            return Err(messages::not_named("uses secrets", "[secrets]"));
        }
        if secrets && !uses("secrets") && !fetches {
            return Err(messages::not_used("[secrets]", "uses a secret"));
        }
        if signing && !uses("secrets") && !fetches {
            return Err(messages::not_used("[signing]", "uses a key"));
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
            ("servers", "[servers.<name>]"),
            ("webhooks", "[webhooks.<name>]"),
            ("notifications", "[notifications.<kind>]"),
            ("package-files", "package_files"),
        ] {
            assert!(problem(nothing.compare(&imports(&[call]))).contains(section));
        }
        nothing.compare(&imports(&["sql"]))
    }

    #[test]
    fn a_key_for_a_server_the_running_part_connects_to_needs_no_line() -> Result<()> {
        let text = "[connects.mailbox]\nports = [993]\nhosts = \"any\"\nwhy = { en = \"Mail\" }";
        declared(text)?.compare(&imports(&["secrets"]))
    }

    #[test]
    fn what_is_named_has_to_be_called() -> Result<()> {
        let hosts = declared("[fetch]\nhosts = [\"api.example.org\"]")?;
        let secret = declared("[secrets]\ntoken = \"Token\"")?;
        let told = declared("[notifications.done]\nen = \"Done\"")?;
        let server = declared("[servers.requests]\nwhy = { en = \"Sends requests\" }")?;

        let brought = declared("package_files = \"data\"")?;

        server.compare(&imports(&["servers", "http-client"]))?;
        brought.compare(&imports(&["package-files"]))?;
        for found in [&brought, &hosts, &secret, &told, &server] {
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
            ("package_files = \"../keys\"", "one folder"),
            ("package_files = \"src\"", "one folder"),
        ] {
            let found = problem(declared(text).map(drop));
            assert!(found.contains(expected), "{text}: {found}");
        }
    }

    #[test]
    fn the_settings_of_the_guide_are_read_and_written() -> Result<()> {
        let guide = include_str!("../../../guide/outside.md");
        let section = guide.split("## Settings of the administrator").nth(1);
        let text = section
            .unwrap_or_default()
            .split("```")
            .nth(1)
            .unwrap_or_default();
        let found = declared(text.trim_start_matches("toml"))?;

        assert!(found.settings["harbour"].required);
        assert_eq!(found.settings["first_day"].choices[1].value, "sunday");
        let written = toml::to_string(&found.settings).unwrap_or_default();
        let again: BTreeMap<String, Described> = toml::from_str(&written).unwrap_or_default();
        assert_eq!(again, found.settings);
        Ok(())
    }

    #[test]
    fn the_paths_of_the_guide_are_read_and_only_a_named_post_is_written() -> Result<()> {
        let guide = include_str!("../../../guide/outside.md");
        let section = guide.split("## Answer programs").nth(1).unwrap_or_default();
        let text = section.split("```").nth(1).unwrap_or_default();
        let found: Declared = toml::from_str(text.trim_start_matches("toml"))
            .map_err(|error| messages::unreadable(error.message()))?;

        let mut serve = found.serves.into_iter().next();
        assert!(serve.as_ref().is_some_and(|one| one.post));
        assert!(found.dav.is_some_and(|dav| dav.principal.len() == 1));
        if let Some(one) = serve.as_mut() {
            one.post = false;
        }
        let written = toml::to_string(&serve).unwrap_or_default();
        assert!(written.contains("path") && !written.contains("post"));
        Ok(())
    }
}
