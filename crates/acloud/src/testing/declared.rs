//! What `plugin.toml` names, to refuse in a local test what the server would.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::fetch::{HeaderValue, Request};
use crate::host::{Fault, FaultKind};
use crate::notifications::Notification;
use crate::{Error, Result};

type Answer<T> = std::result::Result<T, Fault>;

const MAX_TITLE: usize = 300;

#[derive(Default, Deserialize)]
struct Fetch {
    #[serde(default)]
    hosts: BTreeSet<String>,
}

#[derive(Default, Deserialize)]
struct ServerNeed {
    #[serde(default)]
    many: bool,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Hosts {
    Any(String),
    These(Vec<String>),
}

#[derive(Deserialize)]
struct Connects {
    ports: Vec<u16>,
    hosts: Hosts,
}

fn fits(pattern: &str, host: &str) -> bool {
    match pattern.strip_prefix('*') {
        Some(below) => host.len() > below.len() && host.ends_with(below),
        None => pattern == host,
    }
}

#[derive(Deserialize)]
struct SigningKey {
    /// Set if a.cloud makes the key.
    kind: Option<serde::de::IgnoredAny>,
}

#[derive(Default, Deserialize)]
pub(super) struct Declared {
    package_files: Option<String>,
    #[serde(skip)]
    plugin: PathBuf,
    #[serde(default)]
    fetch: Fetch,
    #[serde(default)]
    secrets: BTreeMap<String, String>,
    #[serde(default)]
    signing: BTreeMap<String, SigningKey>,
    #[serde(default)]
    notifications: BTreeMap<String, BTreeMap<String, String>>,
    #[serde(default)]
    servers: BTreeMap<String, ServerNeed>,
    #[serde(default)]
    webhooks: BTreeMap<String, serde::de::IgnoredAny>,
    #[serde(default)]
    connects: BTreeMap<String, Connects>,
    lookups: Option<serde::de::IgnoredAny>,
    #[serde(default)]
    reads_all: Vec<serde::de::IgnoredAny>,
}

fn refused<T>(message: String) -> Answer<T> {
    Err(Fault::new(FaultKind::Invalid, message))
}

pub(super) fn undeclared(name: &str) -> String {
    format!("Declare [signing.{name}] in plugin.toml to get the token itself.")
}

fn made_here(name: &str) -> String {
    format!("[signing.{name}] is a key a.cloud makes: use it with sign and public_key.")
}

fn gaps(text: &str) -> impl Iterator<Item = &str> {
    let after = text.split('{').skip(1);
    after.filter_map(|part| part.split_once('}').map(|(gap, _)| gap))
}

/// The name of the package in `plugin_dir`, empty if there is none.
pub(super) fn package_name(plugin_dir: &Path) -> String {
    #[derive(Deserialize)]
    struct Package {
        name: String,
    }
    #[derive(Deserialize)]
    struct Manifest {
        package: Package,
    }
    let text = std::fs::read_to_string(plugin_dir.join("Cargo.toml")).unwrap_or_default();
    let manifest = toml::from_str::<Manifest>(&text);
    manifest.map(|found| found.package.name).unwrap_or_default()
}

pub(super) fn host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    rest.split(['/', ':', '?', '#']).next().unwrap_or_default()
}

pub(super) fn of_another() -> Fault {
    Fault::new(
        FaultKind::Conflict,
        "this secret belongs to somebody else: take another name",
    )
}

impl Declared {
    /// `None` without a `plugin.toml`: then nothing is compared.
    pub(super) fn load(plugin: &Path) -> Result<Option<Self>> {
        let path = plugin.join("plugin.toml");
        if !path.is_file() {
            return Ok(None);
        }
        let text = std::fs::read_to_string(path).map_err(Error::internal)?;
        let found: Self = toml::from_str(&text).map_err(Error::internal)?;
        Ok(Some(Self {
            plugin: plugin.to_owned(),
            ..found
        }))
    }

    /// The folder with the files the plugin brings.
    pub(super) fn brought(&self) -> Option<PathBuf> {
        let folder = self.package_files.as_ref()?;
        Some(self.plugin.join(folder))
    }

    /// A key an administrator can type as well.
    pub(super) fn typed(&self, name: &str) -> Answer<()> {
        if self.secrets.contains_key(name) || self.signs(name) {
            Ok(())
        } else {
            refused(format!(
                "name the secret {name} under [secrets] in plugin.toml"
            ))
        }
    }

    /// The names under `[secrets]` are those an administrator types.
    pub(super) fn of_a_person(&self, name: &str) -> Answer<()> {
        if self.secrets.contains_key(name) {
            return Err(of_another());
        }
        Ok(())
    }

    /// Keys for servers under `[connects]` have no names of their own there.
    pub(super) fn secret(&self, name: &str) -> Answer<()> {
        if self.connects.is_empty() {
            self.typed(name)
        } else {
            Ok(())
        }
    }

    pub(super) fn signs(&self, name: &str) -> bool {
        self.signing.contains_key(name)
    }

    fn is_own(&self, name: &str) -> bool {
        let key = self.signing.get(name);
        key.is_some_and(|key| key.kind.is_some())
    }

    pub(super) fn own_key(&self, name: &str) -> Answer<()> {
        if self.is_own(name) {
            return Ok(());
        }
        refused(format!(
            "Declare [signing.{name}] with kind = \"rsa-sha256\" in plugin.toml to sign with a key of your own."
        ))
    }

    pub(super) fn typed_key(&self, name: &str) -> Answer<()> {
        if self.is_own(name) {
            return refused(made_here(name));
        }
        Ok(())
    }

    /// A key is kept without a server exactly when `[signing]` names it.
    pub(super) fn kept(&self, name: &str, server: &str) -> Answer<()> {
        match (self.signs(name), server.is_empty()) {
            (true, true) | (false, false) => Ok(()),
            (true, false) => refused("a signing key has no server: set it without one".into()),
            (false, true) => refused(undeclared(name)),
        }
    }

    /// Whether `name` under `[servers]` takes several entries.
    pub(super) fn takes_many(&self, name: &str) -> Answer<bool> {
        match self.servers.get(name) {
            Some(need) => Ok(need.many),
            None => refused(format!("add [servers.{name}] to plugin.toml")),
        }
    }

    pub(super) fn connects(&self, reach: &str, host: &str, port: u16) -> bool {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        self.connects.get(reach).is_some_and(|one| {
            one.ports.contains(&port)
                && match &one.hosts {
                    Hosts::Any(word) => word == "any",
                    Hosts::These(all) => all.iter().any(|pattern| fits(pattern, &host)),
                }
        })
    }

    pub(super) fn reaches(&self, reach: &str, host: &str, port: u16) -> Answer<()> {
        if self.connects(reach, host, port) {
            Ok(())
        } else {
            refused(format!(
                "name {host} and port {port} under [connects.{reach}] in plugin.toml"
            ))
        }
    }

    pub(super) fn reads_all(&self) -> bool {
        !self.reads_all.is_empty()
    }

    pub(super) fn looks_up(&self) -> bool {
        self.lookups.is_some()
    }

    pub(super) fn webhook(&self, name: &str) -> Answer<()> {
        if self.webhooks.contains_key(name) {
            Ok(())
        } else {
            refused(format!("add [webhooks.{name}] to plugin.toml"))
        }
    }

    pub(super) fn server(&self, name: &str, entered: &[&str]) -> Answer<()> {
        if self.fetch.hosts.contains(name) || entered.contains(&name) {
            Ok(())
        } else {
            refused(format!("name {name} under [fetch] hosts in plugin.toml"))
        }
    }

    pub(super) fn notification(&self, sent: &Notification) -> Answer<()> {
        let kind = &sent.kind;
        let Some(texts) = self.notifications.get(kind) else {
            return refused(format!("add [notifications.{kind}] to plugin.toml"));
        };
        let given = |gap: &&str| sent.arguments.iter().any(|(name, _)| name == gap);
        let missing = texts
            .values()
            .flat_map(|text| gaps(text))
            .find(|g| !given(g));
        missing.map_or(Ok(()), |gap| {
            refused(format!("the notification {kind} needs the argument {gap}"))
        })
    }

    /// The words of a notification, as the server fills and cuts them.
    pub(super) fn title(&self, sent: &Notification) -> String {
        let texts = self.notifications.get(&sent.kind);
        let text = texts.and_then(|all| all.get("en").or_else(|| all.values().next()));
        let filled = sent.arguments.iter().fold(
            text.cloned().unwrap_or_default(),
            |filled, (name, value)| filled.replace(&format!("{{{name}}}"), value),
        );
        filled.chars().take(MAX_TITLE).collect()
    }

    pub(super) fn request(&self, request: &Request, entered: &[&str]) -> Answer<()> {
        self.server(host(&request.url), entered)?;
        let mut headers = request.headers.iter();
        headers.try_for_each(|(_, value)| match value {
            HeaderValue::Secret(name)
            | HeaderValue::Bearer(name)
            | HeaderValue::Signed(name, _) => self.secret(name),
            HeaderValue::Plain(_) => Ok(()),
        })
    }
}
