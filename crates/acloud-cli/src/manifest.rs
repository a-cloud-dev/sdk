//! The description of a plugin that the server reads. It is derived, never written
//! by hand.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::build::{self, Built};
use crate::declared::{Dav, Declared, Serve, Server, Signing, Webhook};
use crate::described::Described;
use crate::events;
use crate::facts::{Job, Port, Published, Resource, Subscription, Worker};
use crate::listing::{Change, Listing, Screenshot, Translated};
use crate::openers::{Creates, Opens};
use crate::outgoing::{Connects, Lookups};
use crate::project::Project;
use crate::{Result, messages, surfaces, tools};

/// The first a.cloud that offers everything in `wit/` and in the kit, but for
/// what is under `NEWER`.
const MIN_ACLOUD: &str = "0.8.2";
/// Functions that came later, and the a.cloud that has them. Once every plugin
/// needs that version anyway, its lines go and `MIN_ACLOUD` rises.
const NEWER: [(&str, &str, &str); 17] = [
    ("acloud:service/connections@", "send-secret", "0.8.3"),
    ("acloud:platform/secrets@", "set-mine", "0.8.3"),
    ("acloud:platform/identity@", "standing-of", "0.8.3"),
    ("acloud:platform/farewells@", "given-to", "0.8.3"),
    ("acloud:platform/farewells@", "things", "0.8.3"),
    ("acloud:platform/farewells@", "hand-over", "0.8.3"),
    ("acloud:platform/farewells@", "unregister", "0.8.3"),
    ("acloud:platform/farewells@", "leave", "0.8.4"),
    ("acloud:platform/farewells@", "leave-later", "0.8.4"),
    ("acloud:platform/farewells@", "new-owner", "0.8.4"),
    ("acloud:platform/farewells@", "settled", "0.8.4"),
    ("acloud:platform/package-files@", "list", "0.8.4"),
    ("acloud:platform/package-files@", "get", "0.8.4"),
    ("acloud:platform/package-files@", "read", "0.8.4"),
    ("acloud:platform/directory@", "positions", "0.8.4"),
    ("acloud:platform/profiles@", "allowed", "0.8.4"),
    ("acloud:platform/profiles@", "set-position", "0.8.4"),
];
const PLATFORM: &str = "acloud:platform/";
/// What the server offers to the running part. A port is what needs approval.
const SERVICE: &str = "acloud:service/";
/// Interfaces of the platform that every plugin may use without approval.
const FREE: [&str; 6] = [
    "log",
    "types",
    "transactions",
    "peers",
    "farewells",
    "package-files",
];
/// Time and randomness, which are not another plugin.
const MACHINE: [&str; 2] = ["wasi:clocks/", "wasi:random/"];
pub const ENTRY: &str = "component.wasm";

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capabilities {
    pub scopes: Vec<String>,
    /// The hosts `fetch` may ask.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub http: Vec<String>,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Peers {
    /// Plugins this one also works without.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub optional: Vec<String>,
    /// Plugins this one hears events of. None of them has to be installed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub listens: Vec<String>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Field {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    #[serde(flatten)]
    pub described: Described,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub instance: BTreeMap<String, Field>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Database {
    pub compatible_from: i64,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    /// Who makes the plugin: the first of `authors` in Cargo.toml.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub author: String,
    /// The oldest a.cloud it runs on.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub min_acloud: String,
    pub category: String,
    pub icon: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<String>,
    pub runtime: String,
    pub entry: String,
    /// The folder of the package whose files the plugin reads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_files: Option<String>,
    pub capabilities: Capabilities,
    #[serde(default)]
    pub config: Config,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub database: Option<Database>,
    pub names: Translated,
    pub summaries: Translated,
    pub descriptions: Translated,
    #[serde(default)]
    pub screenshots: Vec<Screenshot>,
    pub changelog: Vec<Change>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resources: Vec<Resource>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Published>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subscriptions: Vec<Subscription>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub jobs: Vec<Job>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ports: Vec<Port>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub workers: Vec<Worker>,
    #[serde(default)]
    pub peers: Peers,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub secrets: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub signing: BTreeMap<String, Signing>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub servers: BTreeMap<String, Server>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub connects: BTreeMap<String, Connects>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lookups: Option<Lookups>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub webhooks: BTreeMap<String, Webhook>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub notifications: BTreeMap<String, Translated>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<tools::Listed>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opens: Vec<Opens>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub creates: Vec<Creates>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub serves: Vec<Serve>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dav: Option<Dav>,
}

/// The capabilities that belong to the interfaces a plugin needs.
pub fn scopes(imports: &[String]) -> Vec<String> {
    imports
        .iter()
        .filter(|name| name.starts_with(PLATFORM))
        .map(|name| name.split('@').next().unwrap_or(name).to_owned())
        .filter(|name| !FREE.iter().any(|free| name.ends_with(&format!("/{free}"))))
        .collect()
}

const STORE: &str = "acloud:platform/sql";

/// What the scripts in `surface/` need.
#[derive(Debug, Clone, Copy, Default)]
struct Page {
    draws: bool,
    keeps: bool,
}

/// What the plugin itself needs, what its page draws with and, if it has
/// tools, that it has them. Migrations need the database even where no
/// statement of the plugin reads it.
fn needed(imports: &[String], page: Page, tools: bool, stores: bool) -> Vec<String> {
    let drawn = page.draws.then(|| surfaces::SCOPE.to_owned());
    let keeps = page.keeps.then(|| surfaces::KEEPS_SCOPE.to_owned());
    let offered = tools.then(|| tools::SCOPE.to_owned());
    let mut listed = scopes(imports);
    if stores && !listed.iter().any(|scope| scope == STORE) {
        listed.push(STORE.to_owned());
    }
    listed
        .into_iter()
        .chain(drawn)
        .chain(keeps)
        .chain(offered)
        .collect()
}

/// Every call to another plugin needs a description added with `acloud-plugin add`.
pub(crate) fn require_known_calls(project: &Project, imports: &[String]) -> Result<()> {
    for name in imports {
        let machine = MACHINE.iter().any(|prefix| name.starts_with(prefix));
        if name.starts_with(PLATFORM) || name.starts_with(SERVICE) || machine {
            continue;
        }
        let plugin = name
            .strip_prefix("plugin:")
            .and_then(|rest| rest.split_once('/'))
            .map(|(plugin, _)| plugin);
        let added = plugin.is_some_and(|plugin| {
            let file = format!("deps/{plugin}.wit");
            project.root.join(file).is_file()
        });
        if !added {
            return Err(messages::unknown_call_target(name, plugin.unwrap_or(name)));
        }
    }
    Ok(())
}

fn english(texts: &Translated) -> String {
    texts.get("en").cloned().unwrap_or_default()
}

fn optional_peers(built: &Built) -> Vec<String> {
    let used = |plugin: &&String| {
        let package = format!("plugin:{plugin}/");
        built.imports.iter().any(|name| name.starts_with(&package))
    };
    built
        .facts
        .optional_peers
        .iter()
        .filter(used)
        .cloned()
        .collect()
}

fn listened(project: &Project, built: &Built) -> Vec<String> {
    let sources: BTreeSet<&String> = built
        .facts
        .subscriptions
        .iter()
        .map(|subscription| &subscription.source)
        .filter(|source| **source != project.name && *source != events::PLATFORM)
        .collect();
    sources.into_iter().cloned().collect()
}

/// The oldest a.cloud that has every function the plugin calls.
fn first_acloud(calls: &BTreeSet<String>) -> &'static str {
    let is_called = |interface: &str, function: &str| {
        let mut calls = calls.iter();
        calls.any(|call| {
            call.starts_with(interface)
                && call
                    .rsplit_once('#')
                    .is_some_and(|(_, name)| name == function)
        })
    };
    let newer = NEWER.iter().rev();
    let mut needed = newer.filter(|(interface, function, _)| is_called(interface, function));
    needed.next().map_or(MIN_ACLOUD, |(_, _, version)| version)
}

pub fn derive(
    project: &Project,
    built: &Built,
    listing: Listing,
    mut declared: Declared,
    floor: Option<i64>,
) -> Manifest {
    let instance = built
        .facts
        .settings
        .values()
        .map(|setting| {
            let described = declared.settings.remove(&setting.name).unwrap_or_default();
            let field = Field {
                kind: setting.kind.clone(),
                default: setting.default.clone(),
                described: Described {
                    required: described.required || setting.required,
                    ..described
                },
            };
            (setting.name.clone(), field)
        })
        .collect();
    Manifest {
        id: project.name.clone(),
        name: english(&listing.names),
        version: project.version.clone(),
        description: english(&listing.summaries),
        author: project.author(),
        min_acloud: first_acloud(&built.calls).to_owned(),
        category: listing.category,
        icon: listing.icon,
        video: listing.video,
        runtime: "component".to_owned(),
        entry: ENTRY.to_owned(),
        package_files: declared.package_files,
        capabilities: Capabilities {
            scopes: needed(
                &built.imports,
                Page {
                    draws: built.draws,
                    keeps: declared.device.is_some_and(|device| device.keeps),
                },
                !built.facts.tools.is_empty(),
                floor.is_some(),
            ),
            http: declared.fetch.hosts,
        },
        config: Config { instance },
        database: floor.map(|compatible_from| Database { compatible_from }),
        names: listing.names,
        summaries: listing.summaries,
        descriptions: listing.descriptions,
        screenshots: listing.screenshots,
        changelog: listing.changelog,
        resources: built.facts.resources.values().cloned().collect(),
        events: built.facts.events.values().cloned().collect(),
        subscriptions: built.facts.subscriptions.iter().cloned().collect(),
        jobs: built.facts.jobs.values().cloned().collect(),
        ports: built.facts.ports.values().cloned().collect(),
        workers: built.facts.workers.values().cloned().collect(),
        peers: Peers {
            optional: optional_peers(built),
            listens: listened(project, built),
        },
        secrets: declared.secrets,
        signing: declared.signing,
        servers: declared.servers,
        connects: declared.connects,
        lookups: declared.lookups,
        webhooks: declared.webhooks,
        notifications: declared.notifications,
        tools: tools::listed(&built.facts),
        opens: declared.opens,
        creates: declared.creates,
        serves: declared.serves,
        dav: declared.dav,
    }
}

pub fn text(manifest: &Manifest) -> Result<String> {
    toml::to_string(manifest).map_err(messages::unreadable_build)
}

/// Fails if a manifest asks for more or less than the plugin uses.
pub fn verify(manifest: &str, component: &[u8], draws: bool) -> Result<Manifest> {
    let manifest: Manifest =
        toml::from_str(manifest).map_err(|error| messages::manifest_differs(&error.to_string()))?;
    let answers = tools::answered(&build::exports(component)?);
    let stores = manifest.database.is_some();
    let declared = &manifest.capabilities.scopes;
    let keeps = draws && declared.iter().any(|scope| scope == surfaces::KEEPS_SCOPE);
    let page = Page { draws, keeps };
    let used = needed(&build::imports(component)?, page, answers, stores);
    if let Some(extra) = declared.iter().find(|scope| !used.contains(scope)) {
        let what = format!("{extra} is declared but not used");
        return Err(messages::manifest_differs(&what));
    }
    if let Some(missing) = used.iter().find(|scope| !declared.contains(scope)) {
        let what = format!("{missing} is used but not declared");
        return Err(messages::manifest_differs(&what));
    }
    if manifest.entry != ENTRY || manifest.runtime != "component" {
        return Err(messages::manifest_differs("the entry file"));
    }
    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::{BTreeSet, MIN_ACLOUD, Page, first_acloud, needed};

    #[test]
    fn only_a_plugin_that_calls_a_newer_function_asks_for_the_newer_a_cloud() {
        let calls = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
        let first = |names: &[&str]| {
            let calls: BTreeSet<String> = calls(names);
            first_acloud(&calls)
        };

        let older = [
            "acloud:platform/secrets@0.1.0#set",
            "acloud:service/connections@0.1.0#connect",
        ];
        assert_eq!(first(&older), MIN_ACLOUD);
        assert_eq!(first(&["acloud:platform/secrets@0.1.0#set-mine"]), "0.8.3");
        assert_eq!(
            first(&["acloud:service/connections@0.1.0#send-secret"]),
            "0.8.3"
        );
        assert_eq!(first(&["other:plugin/api@0.1.0#send-secret"]), MIN_ACLOUD);
        let leaving = [
            "acloud:platform/farewells@1.0.0#things",
            "acloud:platform/farewells@1.0.0#leave",
        ];
        assert_eq!(first(&leaving), "0.8.4");
    }

    #[test]
    fn migrations_ask_for_the_database_also_without_a_query() {
        let logs = ["acloud:platform/log@0.1.0".to_owned()];
        let reads = ["acloud:platform/sql@0.1.0".to_owned()];

        assert!(
            needed(&logs, Page::default(), false, true).contains(&"acloud:platform/sql".to_owned())
        );
        assert_eq!(
            needed(&reads, Page::default(), false, true),
            ["acloud:platform/sql"]
        );
        assert!(
            !needed(&logs, Page::default(), false, false)
                .contains(&"acloud:platform/sql".to_owned())
        );
    }
}
