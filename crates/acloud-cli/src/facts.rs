//! What the macros recorded in the built plugin: routes, tables and settings.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::schema::Table;
use crate::{Result, messages};

const MARK: &[u8] = b"\x01acloud:";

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
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Fact {
    Route(Route),
    Table(Table),
    Setting(Setting),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Facts {
    pub routes: Vec<Route>,
    pub tables: Vec<Table>,
    pub settings: BTreeMap<String, Setting>,
}

fn records(module: &[u8]) -> impl Iterator<Item = &[u8]> {
    module
        .windows(MARK.len())
        .enumerate()
        .filter(|(_, window)| *window == MARK)
        .filter_map(|(at, _)| {
            let rest = &module[at + MARK.len()..];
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

pub fn read(module: &[u8]) -> Result<Facts> {
    let mut facts = Facts::default();
    for record in records(module) {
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
