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

const MAX_IDENTIFIER: usize = 63;

/// The database cuts long names off, which could make two of them equal.
fn identifier(table: &str, columns: &[String], suffix: &str) -> String {
    let full = format!("{table}_{}_{suffix}", columns.join("_"));
    if full.len() <= MAX_IDENTIFIER {
        return full;
    }
    let hash = full.bytes().fold(0x811c_9dc5_u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    format!("{}_{hash:08x}", &full[..MAX_IDENTIFIER - 9])
}

fn reference_name(table: &str, column: &str) -> String {
    identifier(table, &[column.to_owned()], "fkey")
}

/// The columns as a key lists them: rows of one tenant first.
fn keyed(columns: &[String]) -> String {
    let mut list = "\"tenant\"".to_owned();
    for column in columns {
        list.push_str(&format!(", \"{column}\""));
    }
    list
}

fn unique(table: &str, columns: &[String]) -> String {
    format!(
        "CONSTRAINT \"{}\" UNIQUE ({})",
        identifier(table, columns, "key"),
        keyed(columns)
    )
}

fn reference(table: &str, column: &Column) -> String {
    let name = &column.name;
    let target = column.references.as_deref().unwrap_or_default();
    let cascade = match column.on_delete.as_deref() {
        Some("cascade") => " ON DELETE CASCADE",
        _ => "",
    };
    format!(
        "CONSTRAINT \"{}\" FOREIGN KEY (\"tenant\", \"{name}\") \
         REFERENCES \"{target}\" (\"tenant\", \"id\"){cascade}",
        reference_name(table, name)
    )
}

fn index(table: &str, columns: &[String]) -> String {
    format!(
        "CREATE INDEX \"{}\" ON \"{table}\" ({})",
        identifier(table, columns, "idx"),
        keyed(columns)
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
            lines.push(unique(name, std::slice::from_ref(&column.name)));
        }
        if column.references.is_some() {
            lines.push(reference(name, column));
        }
    }
    lines.extend(table.unique.iter().map(|columns| unique(name, columns)));
    let body = lines.join(",\n    ");
    let mut statements = vec![format!("CREATE TABLE \"{name}\" (\n    {body}\n)")];
    let indexed = table.columns.iter().filter(|column| column.index);
    statements.extend(indexed.map(|column| index(name, std::slice::from_ref(&column.name))));
    statements.extend(table.index.iter().map(|columns| index(name, columns)));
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
        Change::AddUnique(table, columns) => {
            alter(table, format!("ADD {}", unique(table, columns)))
        }
        Change::DropUnique(table, columns) => alter(
            table,
            format!("DROP CONSTRAINT \"{}\"", identifier(table, columns, "key")),
        ),
        Change::AddIndex(table, columns) => vec![index(table, columns)],
        Change::DropIndex(table, columns) => {
            vec![format!(
                "DROP INDEX \"{}\"",
                identifier(table, columns, "idx")
            )]
        }
        Change::AddReference(table, column) => {
            alter(table, format!("ADD {}", reference(table, column)))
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
