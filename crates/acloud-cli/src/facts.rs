//! What the macros recorded in the built plugin: routes, tables and settings.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::listing::Translated;
use crate::schema::Table;
use crate::{Result, messages};

const MARK: &[u8] = b"\x01acloud:";
const MORE: &[u8] = b"\x01acloud-more:";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub struct Route {
    pub path: String,
    pub method: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Setting {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub default: Option<String>,
    /// Whether the code cannot do without a value.
    #[serde(default)]
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Subscription {
    pub source: String,
    pub name: String,
}

/// An event the plugin publishes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Published {
    pub name: String,
    /// The kind of thing it is about.
    pub subject: String,
    /// One sentence about what happened, for each language.
    pub text: Translated,
}

/// Work of the plugin, and when it runs without being queued.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub every: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daily: Option<String>,
}

/// A port the running part takes connections on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Port {
    pub name: String,
    pub port: u16,
    /// `always`, `later` or `none`.
    pub encryption: String,
}

/// Work of the running part that needs no connection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Worker {
    pub name: String,
}

/// What an assistant may do for a person.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Tool {
    pub name: String,
    pub access: String,
    pub about: BTreeMap<String, String>,
    /// The JSON Schema of what it takes.
    pub input: serde_json::Value,
}

/// A kind of thing that can be shared.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resource {
    #[serde(rename = "kind", alias = "name")]
    pub name: String,
    pub actions: Vec<String>,
    /// The action a person needs to see one, where it is not `view`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_see: Option<String>,
    /// Who works on one of them at once with others.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live: Option<LiveActions>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LiveActions {
    Shares { read: String, write: String },
    Word(GuardWord),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GuardWord {
    Guarded,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
enum More {
    Event(Published),
    Subscription(Subscription),
    Job(Job),
    Port(Port),
    Worker(Worker),
    Resource(Resource),
    Tool(Tool),
    Page(Route),
    OptionalPeer {
        plugin: String,
    },
    Shape(Shape),
    #[serde(other)]
    Unknown,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Fact {
    Route(Route),
    Table(Table),
    Setting(Setting),
}

/// The fields of a view or of a `#[data]` struct, as the page receives them.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Shape {
    pub name: String,
    pub view: bool,
    pub fields: Vec<(String, Type)>,
    /// The values of an enum without fields.
    #[serde(default)]
    pub choices: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Type {
    Boolean,
    Number,
    String,
    Unknown,
    List(Box<Type>),
    Optional(Box<Type>),
    Map(Box<Type>),
    Named(String),
}

#[derive(Debug, Default, PartialEq)]
pub struct Facts {
    pub routes: Vec<Route>,
    /// The addresses of the page handlers.
    pub pages: Vec<Route>,
    pub tables: Vec<Table>,
    pub settings: BTreeMap<String, Setting>,
    pub events: BTreeMap<String, Published>,
    pub subscriptions: BTreeSet<Subscription>,
    pub jobs: BTreeMap<String, Job>,
    pub ports: BTreeMap<String, Port>,
    pub workers: BTreeMap<String, Worker>,
    pub resources: BTreeMap<String, Resource>,
    pub tools: BTreeMap<String, Tool>,
    pub optional_peers: BTreeSet<String>,
    /// By name. `None` where two different structs have the same name.
    pub shapes: BTreeMap<String, Option<Shape>>,
}

fn records<'m>(module: &'m [u8], mark: &'m [u8]) -> impl Iterator<Item = &'m [u8]> {
    module
        .windows(mark.len())
        .enumerate()
        .filter(move |(_, window)| *window == mark)
        .filter_map(move |(at, _)| {
            let rest = &module[at + mark.len()..];
            let end = rest.iter().position(|byte| *byte == 1)?;
            rest[..end].starts_with(b"{").then(|| &rest[..end])
        })
}

fn shape(path: &str) -> String {
    let parts: Vec<&str> = path
        .split('/')
        .filter(|part| !part.is_empty())
        .map(|part| if part.starts_with('{') { "{}" } else { part })
        .collect();
    parts.join("/")
}

fn check_routes(routes: &[Route]) -> Result<()> {
    let mut seen = std::collections::BTreeSet::new();
    for route in routes {
        if !seen.insert((shape(&route.path), route.method.clone())) {
            return Err(messages::twice_the_same_route(&route.method, &route.path));
        }
    }
    Ok(())
}

fn add<T: PartialEq>(
    found: &mut BTreeMap<String, T>,
    what: &str,
    name: String,
    value: T,
) -> Result<()> {
    match found.insert(name.clone(), value) {
        Some(before) if found.get(&name) != Some(&before) => {
            Err(messages::twice_the_same(what, &name))
        }
        _ => Ok(()),
    }
}

fn read_more(module: &[u8], facts: &mut Facts) -> Result<()> {
    for record in records(module, MORE) {
        match serde_json::from_slice(record).map_err(messages::unreadable_build)? {
            More::Event(found) => {
                let name = found.name.clone();
                add(&mut facts.events, "events", name, found)?;
            }
            More::Subscription(found) => {
                facts.subscriptions.insert(found);
            }
            More::Job(job) => add(&mut facts.jobs, "jobs", job.name.clone(), job)?,
            More::Port(found) => {
                if facts.ports.values().any(|port| port.port == found.port) {
                    return Err(messages::twice_the_same_port(found.port));
                }
                add(&mut facts.ports, "ports", found.name.clone(), found)?;
            }
            More::Worker(found) => {
                add(&mut facts.workers, "workers", found.name.clone(), found)?;
            }
            More::Resource(found) => {
                let name = found.name.clone();
                add(&mut facts.resources, "kinds of things", name, found)?;
            }
            More::Tool(found) => {
                add(&mut facts.tools, "tools", found.name.clone(), found)?;
            }
            More::OptionalPeer { plugin } => {
                facts.optional_peers.insert(plugin);
            }
            More::Page(route) => facts.pages.push(route),
            More::Shape(shape) => {
                let held = facts
                    .shapes
                    .entry(shape.name.clone())
                    .or_insert_with(|| Some(shape.clone()));
                if held.as_ref() != Some(&shape) {
                    *held = None;
                }
            }
            More::Unknown => {}
        }
    }
    Ok(())
}

pub fn read(module: &[u8]) -> Result<Facts> {
    let mut facts = Facts::default();
    for record in records(module, MARK) {
        match serde_json::from_slice(record).map_err(messages::unreadable_build)? {
            Fact::Route(route) => facts.routes.push(route),
            Fact::Table(table) => facts.tables.push(table),
            Fact::Setting(setting) => {
                facts.settings.insert(setting.name.clone(), setting);
            }
        }
    }
    facts.routes.sort();
    facts.tables.sort_by(|a, b| a.name.cmp(&b.name));
    if let Some(pair) = facts
        .tables
        .windows(2)
        .find(|two| two[0].name == two[1].name)
    {
        return Err(messages::twice_the_same_table(&pair[0].name));
    }
    check_routes(&facts.routes)?;
    read_more(module, &mut facts)?;
    facts.pages.sort();
    check_routes(&facts.pages)?;
    Ok(facts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn module(records: &[&str]) -> Vec<u8> {
        let mut bytes = b"\0asm noise \x01acloud:".to_vec();
        for record in records {
            bytes.extend_from_slice(format!("\u{1}acloud:{record}\u{1}pad").as_bytes());
        }
        bytes
    }

    #[test]
    fn routes_with_the_same_shape_are_refused() {
        let found = read(&module(&[
            r#"{"kind":"route","method":"get","path":"/a/{id}"}"#,
            r#"{"kind":"route","method":"get","path":"/a/{other}"}"#,
        ]));

        assert!(found.is_err_and(|failure| failure.problem.contains("two functions")));
    }

    #[test]
    fn two_functions_never_share_a_port() {
        let record = |name: &str| {
            format!(
                "\u{1}acloud-more:{{\"kind\":\"port\",\"name\":\"{name}\",\"port\":7500,\
                 \"encryption\":\"always\"}}\u{1}"
            )
        };

        let found = read((record("one") + &record("two")).as_bytes());

        assert!(found.is_err_and(|failure| failure.problem.contains("port 7500")));
    }

    #[test]
    fn newer_records_are_read_and_unknown_ones_skipped() -> Result<()> {
        let mut bytes = Vec::new();
        for record in [
            r#"{"kind":"job","name":"remind","daily":"03:00"}"#,
            r#"{"kind":"resource","name":"note","actions":["view"]}"#,
            r#"{"kind":"subscription","source":"projects","name":"item-changed"}"#,
            r#"{"kind":"optional-peer","plugin":"contacts"}"#,
            r#"{"kind":"page","method":"get","path":"/"}"#,
            r#"{"kind":"port","name":"notes","port":7500,"encryption":"always"}"#,
            r#"{"kind":"widget","path":"/"}"#,
        ] {
            bytes.extend_from_slice(format!("\u{1}acloud-more:{record}\u{1}").as_bytes());
        }

        let found = read(&bytes)?;

        assert_eq!(found.jobs["remind"].daily.as_deref(), Some("03:00"));
        assert_eq!(found.resources["note"].actions, ["view"]);
        assert_eq!(found.subscriptions.len(), 1);
        assert!(found.optional_peers.contains("contacts"));
        assert_eq!(found.ports["notes"].port, 7500);
        assert_eq!(found.pages[0].path, "/");
        assert!(found.routes.is_empty());
        Ok(())
    }

    #[test]
    fn records_are_read_and_sorted() -> Result<()> {
        let found = read(&module(&[
            r#"{"kind":"route","method":"post","path":"/b"}"#,
            r#"{"kind":"setting","name":"greeting","type":"text","default":"hi"}"#,
            r#"{"kind":"route","method":"get","path":"/a"}"#,
        ]))?;

        assert_eq!(found.routes[0].path, "/a");
        assert_eq!(found.settings.len(), 1);
        Ok(())
    }
}
