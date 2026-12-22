//! The page of a plugin: typed paths for it, and the one file the server sends.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use heck::ToUpperCamelCase;
use serde::Deserialize;

use crate::facts::{Facts, Route};
use crate::project::Project;
use crate::schema::{Column, Table};
use crate::{Failure, Result, messages};

pub const MAX_PAGE_BYTES: usize = 100_000;
const BUILDER: &str = "node_modules/@a-cloud/ui/bin/build.mjs";
const PAGE_FACT: &[u8] = b"\x01acloud-more:";
const METHODS: [&str; 5] = ["get", "post", "put", "patch", "delete"];

#[derive(Deserialize)]
struct Sizes {
    compressed: usize,
}

fn field_type(column: &Column) -> String {
    let plain = match column.kind.as_str() {
        "bool" => "boolean",
        "text" => "string",
        "bytes" => "number[]",
        _ => "number",
    };
    if column.nullable {
        format!("{plain} | null")
    } else {
        plain.to_owned()
    }
}

fn row_types(table: &Table) -> String {
    let name = table.name.to_upper_camel_case();
    let mut row = vec!["id: number".to_owned()];
    let mut new = Vec::new();
    for column in &table.columns {
        let kind = field_type(column);
        row.push(format!("{}: {kind}", column.name));
        if column.kind != "version" {
            let optional = column.nullable || column.kind == "bool";
            let mark = if optional { "?" } else { "" };
            new.push(format!("{}{mark}: {kind}", column.name));
        }
    }
    format!(
        "export type {name} = {{ {} }}\nexport type New{name} = {{ {} }}\n",
        row.join("; "),
        new.join("; ")
    )
}

fn path_type(path: &str) -> String {
    let parts: Vec<&str> = path
        .split('/')
        .map(|part| {
            if part.starts_with('{') {
                "${string}"
            } else {
                part
            }
        })
        .collect();
    let joined = parts.join("/");
    if joined.contains("${") {
        format!("`{joined}`")
    } else {
        format!("'{joined}'")
    }
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Fact {
    Page(Route),
    #[serde(other)]
    Other,
}

/// The addresses of the page handlers, as the build of the plugin records them.
fn page_routes(module: &[u8]) -> Vec<Route> {
    let mut routes: Vec<Route> = module
        .windows(PAGE_FACT.len())
        .enumerate()
        .filter(|(_, window)| *window == PAGE_FACT)
        .filter_map(|(at, _)| {
            let rest = &module[at + PAGE_FACT.len()..];
            let end = rest.iter().position(|byte| *byte == 1)?;
            match serde_json::from_slice(&rest[..end]).ok()? {
                Fact::Page(route) => Some(route),
                Fact::Other => None,
            }
        })
        .collect();
    routes.sort();
    routes.dedup();
    routes
}

fn path_types(routes: &[Route]) -> String {
    let mut methods: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for route in routes {
        if let Some(at) = METHODS.iter().position(|known| *known == route.method) {
            methods.entry(at).or_default().push(path_type(&route.path));
        }
    }
    let is_unknown = methods.is_empty();
    let mut types = String::new();
    let mut functions = String::new();
    for (at, method) in METHODS.iter().enumerate() {
        let paths = match methods.get(&at) {
            Some(paths) => paths.join(" | "),
            None if is_unknown => "string".to_owned(),
            None => continue,
        };
        let name = format!("{}Path", method.to_upper_camel_case());
        let function = if *method == "delete" {
            "remove"
        } else {
            method
        };
        types.push_str(&format!("export type {name} = {paths}\n"));
        functions.push_str(&format!(
            "export const {function} = (path: {name}): {name} => path\n"
        ));
    }
    format!("{types}\n{functions}")
}

fn generated(facts: &Facts, routes: &[Route]) -> String {
    let tables: String = facts.tables.iter().map(row_types).collect();
    format!("{tables}\n{}", path_types(routes))
}

fn write_changed(project: &Project, path: &Path, text: &str) -> Result<()> {
    if std::fs::read_to_string(path).is_ok_and(|held| held == text) {
        return Ok(());
    }
    project.write(path, text.as_bytes())
}

fn install(project: &Project) -> Result<()> {
    if project.root.join(BUILDER).is_file() {
        return Ok(());
    }
    let status = Command::new("npm")
        .args(["install", "--no-audit", "--no-fund"])
        .current_dir(&project.root)
        .status()
        .map_err(|_| node_missing())?;
    if status.success() {
        Ok(())
    } else {
        Err(Failure::with_fix(
            "what the page needs could not be installed; npm showed why above",
            "Fix it and run: acloud build",
        ))
    }
}

fn node_missing() -> Failure {
    Failure::with_fix(
        "a plugin with a page needs Node 22.18 or newer",
        "Install it from https://nodejs.org and run: acloud build",
    )
}

fn bundle(project: &Project) -> Result<Sizes> {
    let out = Command::new("node")
        .arg(BUILDER)
        .arg(".")
        .arg(project.output())
        .current_dir(&project.root)
        .output()
        .map_err(|_| node_missing())?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(Failure::with_fix(
            format!("the page cannot be built\n{}", why.trim()),
            "Fix it and run: acloud build",
        ));
    }
    serde_json::from_slice(&out.stdout).map_err(messages::unreadable_build)
}

fn require_small(compressed: usize) -> Result<()> {
    if compressed <= MAX_PAGE_BYTES {
        return Ok(());
    }
    Err(Failure::with_fix(
        format!(
            "the page is {} KB when compressed, the most is {} KB",
            compressed.div_ceil(1000),
            MAX_PAGE_BYTES / 1000
        ),
        "Remove a large package that page/ imports and run: acloud build",
    ))
}

pub(super) fn build(project: &Project, facts: &Facts, module: &[u8]) -> Result<()> {
    if !project.root.join("page").join("index.tsx").is_file() {
        return Ok(());
    }
    let path = project.root.join("page").join("generated.ts");
    write_changed(project, &path, &generated(facts, &page_routes(module)))?;
    install(project)?;
    require_small(bundle(project)?.compressed)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE: &str = include_str!("../../../../templates/plugin/page/generated.ts");

    fn column(name: &str, kind: &str, nullable: bool) -> Column {
        Column {
            name: name.to_owned(),
            kind: kind.to_owned(),
            nullable,
            unique: false,
            index: false,
            references: None,
        }
    }

    fn route(method: &str, path: &str) -> Route {
        Route {
            method: method.to_owned(),
            path: path.to_owned(),
        }
    }

    #[test]
    fn the_template_holds_what_its_first_build_writes() {
        let facts = Facts {
            tables: vec![Table {
                name: "note".to_owned(),
                columns: vec![
                    column("title", "text", false),
                    column("done", "bool", false),
                ],
            }],
            ..Facts::default()
        };

        assert_eq!(generated(&facts, &[]), TEMPLATE);
    }

    #[test]
    fn page_addresses_are_read_from_the_build() {
        let module = b"noise \x01acloud-more:{\"kind\":\"job\",\"name\":\"a\"}\x01 \x01acloud-more:{\"kind\":\"page\",\"method\":\"get\",\"path\":\"/\"}\x01";

        assert_eq!(page_routes(module), vec![route("get", "/")]);
    }

    #[test]
    fn a_placeholder_becomes_part_of_the_type() {
        let types = path_types(&[route("delete", "/notes/{id}")]);

        assert!(types.contains("export type DeletePath = `/notes/${string}`"));
        assert!(types.contains("export const remove"));
    }

    #[test]
    fn a_page_over_the_limit_is_refused() {
        assert!(require_small(MAX_PAGE_BYTES).is_ok());
        assert!(require_small(MAX_PAGE_BYTES + 1).is_err());
    }
}
