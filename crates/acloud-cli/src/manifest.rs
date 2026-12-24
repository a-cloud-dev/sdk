//! The description of a plugin that the server reads. It is derived, never written
//! by hand.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::build::{self, Built};
use crate::declared::{Declared, Server, Signing, Webhook};
use crate::events;
use crate::facts::{Job, Port, Published, Resource, Subscription};
use crate::listing::{Change, Listing, Screenshot, Translated};
use crate::openers::{Creates, Opens};
use crate::project::Project;
use crate::{Result, messages, surfaces, tools};

const PLATFORM: &str = "acloud:platform/";
/// What the server offers to the running part. A port is what needs approval.
const SERVICE: &str = "acloud:service/";
/// Interfaces of the platform that every plugin may use without approval.
const FREE: [&str; 3] = ["log", "types", "transactions"];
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
    pub category: String,
    pub icon: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<String>,
    pub runtime: String,
    pub entry: String,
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
    #[serde(default)]
    pub peers: Peers,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub secrets: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub signing: BTreeMap<String, Signing>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub servers: BTreeMap<String, Server>,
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

/// What the plugin itself needs, what its page draws with and, if it has
/// tools, that it has them.
fn needed(imports: &[String], draws: bool, tools: bool) -> Vec<String> {
    let drawn = draws.then(|| surfaces::SCOPE.to_owned());
    let offered = tools.then(|| tools::SCOPE.to_owned());
    scopes(imports)
        .into_iter()
        .chain(drawn)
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

pub fn derive(
    project: &Project,
    built: &Built,
    listing: Listing,
    declared: Declared,
    floor: Option<i64>,
) -> Manifest {
    let instance = built
        .facts
        .settings
        .values()
        .map(|setting| {
            let field = Field {
                kind: setting.kind.clone(),
                default: setting.default.clone(),
            };
            (setting.name.clone(), field)
        })
        .collect();
    Manifest {
        id: project.name.clone(),
        name: english(&listing.names),
        version: project.version.clone(),
        description: english(&listing.summaries),
        category: listing.category,
        icon: listing.icon,
        video: listing.video,
        runtime: "component".to_owned(),
        entry: ENTRY.to_owned(),
        capabilities: Capabilities {
            scopes: needed(&built.imports, built.draws, !built.facts.tools.is_empty()),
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
        peers: Peers {
            optional: optional_peers(built),
            listens: listened(project, built),
        },
        secrets: declared.secrets,
        signing: declared.signing,
        servers: declared.servers,
        webhooks: declared.webhooks,
        notifications: declared.notifications,
        tools: tools::listed(&built.facts),
        opens: declared.opens,
        creates: declared.creates,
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
    let used = needed(&build::imports(component)?, draws, answers);
    let declared = &manifest.capabilities.scopes;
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
