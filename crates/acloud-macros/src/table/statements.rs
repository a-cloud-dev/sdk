//! The statement texts of a table, written while the plugin is built.

use super::columns::{Parsed, Role};

pub(super) struct Statements {
    pub(super) insert: String,
    pub(super) find: String,
    pub(super) update: String,
    pub(super) delete: String,
    pub(super) delete_unchanged: String,
    pub(super) select: String,
    pub(super) count: String,
}

fn quoted(name: &str) -> String {
    format!("\"{name}\"")
}

fn list<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
    let quoted: Vec<String> = names.into_iter().map(quoted).collect();
    quoted.join(", ")
}

fn insert(table: &str, data: &[&str], version: Option<&str>, returning: &str) -> String {
    let mut values: Vec<String> = (1..=data.len()).map(|at| format!("${at}")).collect();
    let mut names = data.to_vec();
    if let Some(version) = version {
        names.push(version);
        values.push("1".to_owned());
    }
    if names.is_empty() {
        return format!("INSERT INTO {table} DEFAULT VALUES RETURNING {returning}");
    }
    let (names, values) = (list(names), values.join(", "));
    format!("INSERT INTO {table} ({names}) VALUES ({values}) RETURNING {returning}")
}

fn update(table: &str, data: &[&str], version: Option<&str>, returning: &str) -> String {
    let mut changes: Vec<String> = data
        .iter()
        .enumerate()
        .map(|(at, name)| format!("{} = ${}", quoted(name), at + 1))
        .collect();
    let key = data.len() + 1;
    let mut filter = format!("\"id\" = ${key}");
    if let Some(version) = version.map(quoted) {
        changes.push(format!("{version} = {version} + 1"));
        filter = format!("{filter} AND {version} = ${}", key + 1);
    }
    if changes.is_empty() {
        changes.push("\"id\" = \"id\"".to_owned());
    }
    let changes = changes.join(", ");
    format!("UPDATE {table} SET {changes} WHERE {filter} RETURNING {returning}")
}

pub(super) fn of(table: &Parsed) -> Statements {
    let name = quoted(&table.name);
    let data: Vec<&str> = table
        .columns
        .iter()
        .filter(|c| c.role == Role::Data)
        .map(|c| c.name.as_str())
        .collect();
    let version = table
        .columns
        .iter()
        .find(|c| c.role == Role::Version)
        .map(|c| c.name.as_str());
    let columns = list(table.columns.iter().map(|c| c.name.as_str()));
    let delete = format!("DELETE FROM {name} WHERE \"id\" = $1");
    let unchanged = version.map(|v| format!(" AND {} = $2", quoted(v)));
    Statements {
        insert: insert(&name, &data, version, &columns),
        find: format!("SELECT {columns} FROM {name} WHERE \"id\" = $1"),
        update: update(&name, &data, version, &columns),
        delete_unchanged: format!("{delete}{} RETURNING \"id\"", unchanged.unwrap_or_default()),
        delete: format!("{delete} RETURNING \"id\""),
        select: format!("SELECT {columns} FROM {name}"),
        count: format!("SELECT count(*) FROM {name}"),
    }
}
