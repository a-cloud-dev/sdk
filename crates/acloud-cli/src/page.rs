//! The page of a plugin: typed paths for it, and the one file the server sends.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use heck::ToUpperCamelCase;
use serde_json::{Map, Value};

use crate::facts::{Facts, Route};
use crate::listing::Translated;
use crate::project::Project;
use crate::schema::{Column, Table};
use crate::{Failure, Result, messages, surfaces};

mod builder;
mod packages;
mod views;

use builder::Builder;
use packages::Packages;

/// What stays ready for the page between two builds.
#[derive(Default)]
pub struct Workplace {
    packages: Packages,
    builder: Builder,
}

pub const MAX_PAGE_BYTES: usize = 250_000;
/// The languages a.cloud shows a page in.
const SHOWN: [&str; 2] = ["en", "de"];
const METHODS: [&str; 5] = ["get", "post", "put", "patch", "delete"];

fn field_type(column: &Column) -> String {
    let plain = match column.kind.as_str() {
        "bool" => "boolean",
        "text" | "timestamp" | "uuid" => "string",
        "json" => "unknown",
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

fn generated(facts: &Facts) -> String {
    let tables: String = facts.tables.iter().map(row_types).collect();
    let views = views::types(facts);
    format!("{tables}{views}\n{}", path_types(&facts.pages))
}

/// Writes the file unless it holds this text already, and says whether it did.
fn write_changed(project: &Project, path: &Path, text: &str) -> Result<bool> {
    if std::fs::read_to_string(path).is_ok_and(|held| held == text) {
        return Ok(false);
    }
    project.write(path, text.as_bytes())?;
    Ok(true)
}

/// The folder of a `@a-cloud/ui` that is linked from the SDK and was never
/// installed itself, so that nothing it needs is there.
fn unready_link(root: &Path) -> Option<PathBuf> {
    let ui = root.join("node_modules/@a-cloud/ui").canonicalize().ok()?;
    let is_linked = !ui.starts_with(root.canonicalize().ok()?);
    (is_linked && !ui.join("node_modules/esbuild").exists()).then_some(ui)
}

fn require_ready(root: &Path) -> Result<()> {
    match unready_link(root) {
        None => Ok(()),
        Some(ui) => Err(Failure::with_fix(
            "the page tools of the SDK are not installed yet",
            format!(
                "Once, run: npm install --no-package-lock --prefix {}",
                ui.display()
            ),
        )),
    }
}

pub(crate) fn node_missing() -> Failure {
    Failure::with_fix(
        "a plugin with a page needs Node 22.18 or newer",
        "Install it from https://nodejs.org and run: acloud-plugin build",
    )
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
        "Remove a large package that page/ imports and run: acloud-plugin build",
    ))
}

fn is_there(project: &Project) -> bool {
    project.root.join("page").join("index.tsx").is_file()
}

/// Starts on the page before the code is compiled, or on its tools if they are missing.
pub(crate) fn begin(project: &Project, page: &mut Workplace) -> Result<()> {
    if !is_there(project) {
        return Ok(());
    }
    if !page.packages.are_there(project) {
        return page.packages.begin(project);
    }
    if unready_link(&project.root).is_none() {
        page.builder.ask(project)?;
    }
    Ok(())
}

pub(crate) fn finish(project: &Project, facts: &Facts, page: &mut Workplace) -> Result<()> {
    if !is_there(project) {
        return surfaces::require_page(project);
    }
    let path = project.root.join("page").join("generated.ts");
    let is_changed = write_changed(project, &path, &generated(facts))?;
    page.packages.finish(project)?;
    let builder = &mut page.builder;
    require_ready(&project.root)?;
    if is_changed || !builder.is_asked() {
        builder.ask(project)?;
    }
    require_small(builder.answer(project)?)
}

/// Puts the name of the listing into the built page, for the bar.
pub(crate) fn name(project: &Project, names: &Translated) -> Result<()> {
    if !is_there(project) {
        return Ok(());
    }
    let path = project.output().join("page.json");
    let built = project.read(&path)?;
    let mut page: Map<String, Value> =
        serde_json::from_str(&built).map_err(messages::unreadable_build)?;
    let shown = SHOWN.iter().filter_map(|code| names.get_key_value(*code));
    let shown = shown.map(|(code, name)| (code.clone(), Value::from(name.as_str())));
    page.insert("name".to_owned(), Value::Object(shown.collect()));
    let named = Value::Object(page).to_string();
    project.write(&path, named.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::{Shape, Type};

    const TEMPLATE: &str = include_str!("../../../templates/plugin/page/generated.ts");

    fn column(name: &str, kind: &str, nullable: bool) -> Column {
        Column {
            name: name.to_owned(),
            kind: kind.to_owned(),
            nullable,
            unique: false,
            index: false,
            references: None,
            on_delete: None,
            person: None,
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
            shapes: [(
                "Notes".to_owned(),
                Some(Shape {
                    name: "Notes".to_owned(),
                    choices: Vec::new(),
                    view: true,
                    fields: vec![(
                        "notes".to_owned(),
                        Type::List(Box::new(Type::Named("Note".to_owned()))),
                    )],
                }),
            )]
            .into(),
            tables: vec![Table {
                name: "note".to_owned(),
                columns: vec![
                    column("title", "text", false),
                    column("done", "bool", false),
                ],
                unique: Vec::new(),
                index: Vec::new(),
            }],
            pages: vec![
                route("get", "/"),
                route("post", "/"),
                route("post", "/{id}/done"),
            ],
            ..Facts::default()
        };

        assert_eq!(generated(&facts), TEMPLATE);
    }

    #[test]
    fn columns_have_the_types_their_json_has() {
        let types =
            ["timestamp", "uuid", "json"].map(|kind| field_type(&column("value", kind, false)));

        assert_eq!(types, ["string", "string", "unknown"]);
        assert_eq!(
            field_type(&column("at", "timestamp", true)),
            "string | null"
        );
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

    #[test]
    fn a_linked_sdk_without_its_tools_is_named() -> std::io::Result<()> {
        let folder = std::env::temp_dir().join(format!("acloud-link-{}", std::process::id()));
        let (plugin, ui) = (folder.join("plugin"), folder.join("ui"));
        std::fs::create_dir_all(plugin.join("node_modules/@a-cloud"))?;
        std::fs::create_dir_all(&ui)?;
        std::os::unix::fs::symlink(&ui, plugin.join("node_modules/@a-cloud/ui"))?;

        let named = unready_link(&plugin);
        std::fs::create_dir_all(ui.join("node_modules/esbuild"))?;
        let ready = unready_link(&plugin);

        assert_eq!(named, Some(ui.canonicalize()?));
        assert_eq!(ready, None);
        std::fs::remove_dir_all(&folder)
    }
}
