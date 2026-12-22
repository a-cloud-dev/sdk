use super::{Change, Column, Table};

fn sql_type(kind: &str) -> &'static str {
    match kind {
        "bool" => "boolean",
        "i32" => "integer",
        "i64" | "version" => "bigint",
        "f64" => "double precision",
        "bytes" => "bytea",
        "timestamp" => "timestamptz",
        "uuid" => "uuid",
        "json" => "jsonb",
        _ => "text",
    }
}

/// The value rows get that were written before the column existed.
fn fill(kind: &str) -> &'static str {
    match kind {
        "bool" => "false",
        "i32" | "i64" | "f64" => "0",
        "version" => "1",
        "bytes" => "''::bytea",
        "timestamp" => "'1970-01-01 00:00:00+00'",
        "uuid" => "'00000000-0000-0000-0000-000000000000'",
        "json" => "'{}'::jsonb",
        _ => "''",
    }
}

fn definition(column: &Column, with_default: bool) -> String {
    let mut text = format!("\"{}\" {}", column.name, sql_type(&column.kind));
    if !column.nullable {
        text.push_str(" NOT NULL");
        if with_default || column.kind == "version" {
            text.push_str(&format!(" DEFAULT {}", fill(&column.kind)));
        }
    }
    text
}

fn unique_name(table: &str, column: &str) -> String {
    format!("{table}_{column}_key")
}

fn index_name(table: &str, column: &str) -> String {
    format!("{table}_{column}_idx")
}

fn reference_name(table: &str, column: &str) -> String {
    format!("{table}_{column}_fkey")
}

fn unique(table: &str, column: &str) -> String {
    format!(
        "CONSTRAINT \"{}\" UNIQUE (\"tenant\", \"{column}\")",
        unique_name(table, column)
    )
}

fn reference(table: &str, column: &str, target: &str) -> String {
    format!(
        "CONSTRAINT \"{}\" FOREIGN KEY (\"tenant\", \"{column}\") \
         REFERENCES \"{target}\" (\"tenant\", \"id\")",
        reference_name(table, column)
    )
}

fn index(table: &str, column: &str) -> String {
    format!(
        "CREATE INDEX \"{}\" ON \"{table}\" (\"tenant\", \"{column}\")",
        index_name(table, column)
    )
}

fn create(table: &Table) -> Vec<String> {
    let name = &table.name;
    let mut lines = vec![
        "\"tenant\" text NOT NULL".to_owned(),
        "\"id\" bigint GENERATED ALWAYS AS IDENTITY".to_owned(),
    ];
    lines.extend(table.columns.iter().map(|c| definition(c, false)));
    lines.push("PRIMARY KEY (\"tenant\", \"id\")".to_owned());
    for column in &table.columns {
        if column.unique {
            lines.push(unique(name, &column.name));
        }
        if let Some(target) = &column.references {
            lines.push(reference(name, &column.name, target));
        }
    }
    let body = lines.join(",\n    ");
    let mut statements = vec![format!("CREATE TABLE \"{name}\" (\n    {body}\n)")];
    let indexed = table.columns.iter().filter(|column| column.index);
    statements.extend(indexed.map(|column| index(name, &column.name)));
    statements
}

fn alter(table: &str, action: impl AsRef<str>) -> Vec<String> {
    vec![format!("ALTER TABLE \"{table}\" {}", action.as_ref())]
}

fn statements(change: &Change) -> Vec<String> {
    match change {
        Change::CreateTable(table) => create(table),
        Change::DropTable(table) => vec![format!("DROP TABLE \"{table}\"")],
        Change::AddColumn(table, column) => {
            alter(table, format!("ADD COLUMN {}", definition(column, true)))
        }
        Change::DropColumn(table, column) => alter(table, format!("DROP COLUMN \"{column}\"")),
        Change::AllowNull(table, column) => alter(
            table,
            format!("ALTER COLUMN \"{}\" DROP NOT NULL", column.name),
        ),
        Change::RequireValue(table, column) => {
            let name = &column.name;
            let value = fill(&column.kind);
            let mut out = vec![format!(
                "UPDATE \"{table}\" SET \"{name}\" = {value} WHERE \"{name}\" IS NULL"
            )];
            out.extend(alter(
                table,
                format!("ALTER COLUMN \"{name}\" SET NOT NULL"),
            ));
            out
        }
        Change::AddUnique(table, column) => alter(table, format!("ADD {}", unique(table, column))),
        Change::DropUnique(table, column) => alter(
            table,
            format!("DROP CONSTRAINT \"{}\"", unique_name(table, column)),
        ),
        Change::AddIndex(table, column) => vec![index(table, column)],
        Change::DropIndex(table, column) => {
            vec![format!("DROP INDEX \"{}\"", index_name(table, column))]
        }
        Change::AddReference(table, column, target) => {
            alter(table, format!("ADD {}", reference(table, column, target)))
        }
        Change::DropReference(table, column) => alter(
            table,
            format!("DROP CONSTRAINT \"{}\"", reference_name(table, column)),
        ),
    }
}

pub(super) fn render(changes: &[Change]) -> String {
    changes
        .iter()
        .flat_map(statements)
        .map(|statement| format!("{statement};\n"))
        .collect::<Vec<_>>()
        .join("\n")
}
