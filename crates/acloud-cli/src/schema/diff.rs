use super::{Column, Table};
use crate::{Result, messages};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    CreateTable(Table),
    DropTable(String),
    AddColumn(String, Column),
    DropColumn(String, String),
    AllowNull(String, Column),
    RequireValue(String, Column),
    AddUnique(String, Vec<String>),
    DropUnique(String, Vec<String>),
    AddIndex(String, Vec<String>),
    DropIndex(String, Vec<String>),
    AddReference(String, Column),
    DropReference(String, String),
}

impl Change {
    /// What a person could lose, if anything.
    pub fn loss(&self) -> Option<String> {
        match self {
            Self::DropTable(table) => Some(format!("the table {table} is removed")),
            Self::DropColumn(table, column) => Some(format!("{table}.{column} is removed")),
            Self::RequireValue(table, column) => Some(format!(
                "{table}.{} no longer allows empty values; empty ones are filled in",
                column.name
            )),
            _ => None,
        }
    }
}

fn find<'a>(tables: &'a [Table], name: &str) -> Option<&'a Table> {
    tables.iter().find(|table| table.name == name)
}

fn column<'a>(table: &'a Table, name: &str) -> Option<&'a Column> {
    table.columns.iter().find(|column| column.name == name)
}

fn depends_on(table: &Table, other: &str) -> bool {
    table.name != other
        && table
            .columns
            .iter()
            .any(|column| column.references.as_deref() == Some(other))
}

/// Puts tables that others refer to first.
fn ordered(mut tables: Vec<Table>) -> Result<Vec<Table>> {
    let mut done = Vec::with_capacity(tables.len());
    while !tables.is_empty() {
        let ready = tables
            .iter()
            .position(|table| !tables.iter().any(|other| depends_on(table, &other.name)));
        match ready {
            Some(at) => done.push(tables.remove(at)),
            None => {
                let names: Vec<String> = tables.into_iter().map(|t| t.name).collect();
                return Err(messages::circular_tables(&names));
            }
        }
    }
    Ok(done)
}

fn column_changes(table: &str, old: &Column, new: &Column, out: &mut Vec<Change>) -> Result<()> {
    if old.kind != new.kind {
        return Err(messages::type_changed(table, &new.name));
    }
    let (table, name) = (table.to_owned(), new.name.clone());
    let reference_changed = old.references != new.references || old.on_delete != new.on_delete;
    if reference_changed && old.references.is_some() {
        out.push(Change::DropReference(table.clone(), name.clone()));
    }
    if old.unique && !new.unique {
        out.push(Change::DropUnique(table.clone(), vec![name.clone()]));
    }
    if old.index && !new.index {
        out.push(Change::DropIndex(table.clone(), vec![name.clone()]));
    }
    if !old.nullable && new.nullable {
        out.push(Change::AllowNull(table.clone(), new.clone()));
    }
    if old.nullable && !new.nullable {
        out.push(Change::RequireValue(table.clone(), new.clone()));
    }
    if !old.unique && new.unique {
        out.push(Change::AddUnique(table.clone(), vec![name.clone()]));
    }
    if !old.index && new.index {
        out.push(Change::AddIndex(table.clone(), vec![name.clone()]));
    }
    if reference_changed && new.references.is_some() {
        out.push(Change::AddReference(table, new.clone()));
    }
    Ok(())
}

fn added_column(table: &str, new: &Column, out: &mut Vec<Change>) {
    let (table, name) = (table.to_owned(), new.name.clone());
    out.push(Change::AddColumn(table.clone(), new.clone()));
    if new.unique {
        out.push(Change::AddUnique(table.clone(), vec![name.clone()]));
    }
    if new.index {
        out.push(Change::AddIndex(table.clone(), vec![name.clone()]));
    }
    if new.references.is_some() {
        out.push(Change::AddReference(table, new.clone()));
    }
}

/// Those of `from` that `other` does not have.
fn missing<'a>(
    from: &'a [Vec<String>],
    other: &'a [Vec<String>],
) -> impl Iterator<Item = Vec<String>> + 'a {
    from.iter().filter(|found| !other.contains(found)).cloned()
}

fn table_changes(old: &Table, new: &Table, out: &mut Vec<Change>) -> Result<()> {
    let name = &new.name;
    let dropped = missing(&old.unique, &new.unique);
    out.extend(dropped.map(|columns| Change::DropUnique(name.clone(), columns)));
    let dropped = missing(&old.index, &new.index);
    out.extend(dropped.map(|columns| Change::DropIndex(name.clone(), columns)));
    for found in &new.columns {
        match column(old, &found.name) {
            Some(before) => column_changes(&new.name, before, found, out)?,
            None => added_column(&new.name, found, out),
        }
    }
    let removed = old
        .columns
        .iter()
        .filter(|before| column(new, &before.name).is_none());
    out.extend(removed.map(|c| Change::DropColumn(new.name.clone(), c.name.clone())));
    let added = missing(&new.unique, &old.unique);
    out.extend(added.map(|columns| Change::AddUnique(name.clone(), columns)));
    let added = missing(&new.index, &old.index);
    out.extend(added.map(|columns| Change::AddIndex(name.clone(), columns)));
    Ok(())
}

/// The steps from the tables in `old` to the tables in `new`.
pub fn changes(old: &[Table], new: &[Table]) -> Result<Vec<Change>> {
    let created = new
        .iter()
        .filter(|table| find(old, &table.name).is_none())
        .cloned()
        .collect();
    let mut out: Vec<Change> = ordered(created)?
        .into_iter()
        .map(Change::CreateTable)
        .collect();
    for table in new {
        if let Some(before) = find(old, &table.name) {
            table_changes(before, table, &mut out)?;
        }
    }
    let dropped = old
        .iter()
        .filter(|table| find(new, &table.name).is_none())
        .cloned()
        .collect();
    let dropped = ordered(dropped)?.into_iter().rev();
    out.extend(dropped.map(|table| Change::DropTable(table.name)));
    Ok(out)
}
