//! Columns that hold a person, and whether they say what becomes of the row.

use super::{Column, Table};

const PEOPLE: [&str; 18] = [
    "account", "actor", "assignee", "author", "by", "claimer", "driver", "editor", "grantee",
    "lead", "member", "owner", "person", "reporter", "sender", "signer", "user", "whom",
];
const NOT_PEOPLE: [&str; 3] = ["group_by", "order_by", "sort_by"];

fn holds_a_person(column: &Column) -> bool {
    let name = column.name.strip_suffix("_id").unwrap_or(&column.name);
    let last = name.rsplit('_').next().unwrap_or(name);
    column.kind == "text" && PEOPLE.contains(&last) && !NOT_PEOPLE.contains(&name)
}

/// `table.column` of everything that looks like a person and has no mark.
pub fn unmarked(tables: &[Table]) -> Vec<String> {
    let columns = tables
        .iter()
        .flat_map(|table| table.columns.iter().map(move |column| (table, column)));
    columns
        .filter(|(_, column)| column.person.is_none() && holds_a_person(column))
        .map(|(table, column)| format!("{}.{}", table.name, column.name))
        .collect()
}
