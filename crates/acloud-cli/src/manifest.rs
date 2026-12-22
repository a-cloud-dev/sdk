//! The description of a plugin that the server reads. It is derived, never written
//! by hand.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::build::{self, Built};
use crate::listing::{Change, Listing, Screenshot, Translated};
use crate::project::Project;
use crate::{Result, messages};

const PLATFORM: &str = "acloud:platform/";
pub const ENTRY: &str = "component.wasm";

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capabilities {
    pub scopes: Vec<String>,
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
}

/// The capabilities that belong to the interfaces a plugin needs.
pub fn scopes(imports: &[String]) -> Vec<String> {
    imports
        .iter()
        .filter(|name| name.starts_with(PLATFORM))
        .map(|name| name.split('@').next().unwrap_or(name).to_owned())
        .collect()
}

/// Every call to another plugin needs a description added with `acloud add`.
pub(crate) fn require_known_calls(project: &Project, imports: &[String]) -> Result<()> {
    for name in imports {
        if name.starts_with(PLATFORM) {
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

pub fn derive(project: &Project, built: &Built, listing: Listing, floor: Option<i64>) -> Manifest {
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
            scopes: scopes(&built.imports),
        },
        config: Config { instance },
        database: floor.map(|compatible_from| Database { compatible_from }),
        names: listing.names,
        summaries: listing.summaries,
        descriptions: listing.descriptions,
        screenshots: listing.screenshots,
        changelog: listing.changelog,
    }
}

pub fn text(manifest: &Manifest) -> Result<String> {
    toml::to_string(manifest).map_err(messages::unreadable_build)
}

/// Fails if a manifest asks for more or less than the plugin uses.
pub fn verify(manifest: &str, component: &[u8]) -> Result<Manifest> {
    let manifest: Manifest =
        toml::from_str(manifest).map_err(|error| messages::manifest_differs(&error.to_string()))?;
    let used = scopes(&build::imports(component)?);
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
