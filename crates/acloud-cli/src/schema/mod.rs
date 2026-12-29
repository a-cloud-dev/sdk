//! The tables of a plugin, and the numbered changes that lead to them.

mod diff;
mod people;
mod sql;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::project::Project;
use crate::{Result, messages};

pub use diff::{Change, changes};
pub use people::unmarked;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Column {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub nullable: bool,
    pub unique: bool,
    pub index: bool,
    pub references: Option<String>,
    /// What happens to the row when the one it refers to is deleted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_delete: Option<String>,
    /// Whether the row `goes` with the person in this column or `stays`.
    #[serde(default, skip_serializing)]
    pub person: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table {
    pub name: String,
    pub columns: Vec<Column>,
    /// Keys and indexes over several columns.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unique: Vec<Vec<String>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub index: Vec<Vec<String>>,
}

/// What the migrations written so far add up to.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recorded {
    /// The number of the newest migration.
    pub migration: i64,
    /// The newest migration that removed something.
    pub floor: i64,
    pub tables: Vec<Table>,
}

/// A migration that was written.
#[derive(Debug, PartialEq, Eq)]
pub struct Written {
    pub path: PathBuf,
    pub statements: String,
}

pub fn directory(root: &Path) -> PathBuf {
    root.join("migrations")
}

fn record_path(root: &Path) -> PathBuf {
    directory(root).join("schema.json")
}

pub fn recorded(project: &Project) -> Result<Recorded> {
    let path = record_path(&project.root);
    if !path.exists() {
        return Ok(Recorded::default());
    }
    serde_json::from_str(&project.read(&path)?).map_err(|error| messages::file(&path, error))
}

pub fn require_recorded(project: &Project, tables: &[Table]) -> Result<Recorded> {
    let recorded = recorded(project)?;
    if changes(&recorded.tables, tables)?.is_empty() {
        Ok(recorded)
    } else {
        Err(messages::schema_changed())
    }
}

/// The migrations in the folder with their numbers, lowest first.
fn numbered(root: &Path) -> Result<Vec<(i64, String)>> {
    let folder = directory(root);
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    for entry in std::fs::read_dir(&folder).map_err(|e| messages::file(&folder, e))? {
        let path = entry.map_err(|e| messages::file(&folder, e))?.path();
        let name = path.file_name().and_then(|name| name.to_str());
        let Some(name) = name.filter(|name| name.ends_with(".sql")) else {
            continue;
        };
        if let Some(number) = name
            .split('_')
            .next()
            .and_then(|digits| digits.parse().ok())
        {
            found.push((number, name.to_owned()));
        }
    }
    found.sort();
    Ok(found)
}

fn next_number(root: &Path, recorded: i64) -> Result<i64> {
    let written = numbered(root)?.last().map_or(0, |(number, _)| *number);
    Ok(recorded.max(written) + 1)
}

fn require_distinct(root: &Path) -> Result<()> {
    let found = numbered(root)?;
    match found.windows(2).find(|pair| pair[0].0 == pair[1].0) {
        Some(pair) => Err(messages::migration_number_twice(&pair[0].1, &pair[1].1)),
        None => Ok(()),
    }
}

/// Every migration must be one the server runs.
pub fn require_runnable(project: &Project) -> Result<()> {
    require_distinct(&project.root)?;
    let folder = directory(&project.root);
    if !folder.is_dir() {
        return Ok(());
    }
    for entry in std::fs::read_dir(&folder).map_err(|e| messages::file(&folder, e))? {
        let path = entry.map_err(|e| messages::file(&folder, e))?.path();
        if path.extension().is_some_and(|extension| extension == "sql") {
            acloud_gate::migration(&project.read(&path)?)
                .map_err(|reason| messages::migration_refused(&path, &reason.message))?;
        }
    }
    Ok(())
}

fn valid_migration_name(name: &str) -> bool {
    (1..=60).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

fn require_known_references(tables: &[Table]) -> Result<()> {
    for table in tables {
        for column in &table.columns {
            let Some(target) = &column.references else {
                continue;
            };
            if !tables.iter().any(|found| &found.name == target) {
                return Err(messages::unknown_reference(
                    &table.name,
                    &column.name,
                    target,
                ));
            }
        }
    }
    Ok(())
}

fn next_file(project: &Project, number: i64, name: &str) -> PathBuf {
    directory(&project.root).join(format!("{number:04}_{name}.sql"))
}

/// Writes the migration from the recorded tables to `tables`, if they differ.
pub fn migrate(
    project: &Project,
    tables: &[Table],
    name: Option<&str>,
    allow_data_loss: bool,
) -> Result<Option<Written>> {
    require_known_references(tables)?;
    let recorded = recorded(project)?;
    let changes = changes(&recorded.tables, tables)?;
    if changes.is_empty() {
        return Ok(None);
    }
    let losses: Vec<String> = changes.iter().filter_map(Change::loss).collect();
    if !losses.is_empty() && !allow_data_loss {
        return Err(messages::data_would_be_lost(&losses));
    }
    let number = next_number(&project.root, recorded.migration)?;
    let default = if number == 1 { "initial" } else { "change" };
    let name = name.unwrap_or(default);
    if !valid_migration_name(name) {
        return Err(messages::bad_migration_name(name));
    }
    let statements = sql::render(&changes);
    let path = next_file(project, number, name);
    project.write(&path, statements.as_bytes())?;
    let record = Recorded {
        migration: number,
        floor: if losses.is_empty() {
            recorded.floor
        } else {
            number
        },
        tables: tables.to_vec(),
    };
    write_record(project, &record)?;
    Ok(Some(Written { path, statements }))
}

fn write_record(project: &Project, record: &Recorded) -> Result<()> {
    let path = record_path(&project.root);
    let mut text =
        serde_json::to_string_pretty(record).map_err(|error| messages::file(&path, error))?;
    text.push('\n');
    project.write(&path, text.as_bytes())
}
