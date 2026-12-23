//! The tools of a plugin: how the manifest lists them and the files with the
//! schema of their input.

use serde::{Deserialize, Serialize};

use crate::facts::Facts;
use crate::project::Project;
use crate::{Result, messages};

pub const SCOPE: &str = "acloud:platform/assistant-tools";
const EXPORT: &str = "acloud:platform/assistant-tools@";
const MOST: usize = 32;
const LARGEST_SCHEMA: usize = 16 * 1024;

/// One tool as `manifest.toml` lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listed {
    pub name: String,
    pub about: std::collections::BTreeMap<String, String>,
    pub access: String,
    pub input: String,
}

fn file(name: &str) -> String {
    format!("tools/{name}.json")
}

pub fn listed(facts: &Facts) -> Vec<Listed> {
    let tools = facts.tools.values();
    tools
        .map(|tool| Listed {
            name: tool.name.clone(),
            about: tool.about.clone(),
            access: tool.access.clone(),
            input: file(&tool.name),
        })
        .collect()
}

/// Whether the built plugin answers tool calls.
pub fn answered(exports: &[String]) -> bool {
    exports.iter().any(|name| name.starts_with(EXPORT))
}

/// The schema files a manifest names.
pub fn files(manifest: &str) -> Result<Vec<String>> {
    #[derive(Deserialize)]
    struct Named {
        #[serde(default)]
        tools: Vec<Listed>,
    }
    let named: Named = toml::from_str(manifest).map_err(messages::unreadable_build)?;
    Ok(named.tools.into_iter().map(|tool| tool.input).collect())
}

/// Writes the schema of each tool next to the built plugin.
pub fn write(project: &Project, facts: &Facts) -> Result<()> {
    if facts.tools.len() > MOST {
        return Err(messages::too_many_tools(MOST));
    }
    for tool in facts.tools.values() {
        let schema = tool.input.to_string();
        if schema.len() > LARGEST_SCHEMA {
            return Err(messages::tool_takes_too_much(&tool.name));
        }
        let path = project.output().join(file(&tool.name));
        project.write(&path, schema.as_bytes())?;
    }
    Ok(())
}
