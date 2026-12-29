use std::error::Error;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use postgres::{Config, NoTls};

use super::{Column, Table, changes, next_number, require_distinct, sql, unmarked};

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

fn event(columns: Vec<Column>) -> Table {
    Table {
        name: "event".to_owned(),
        columns,
        unique: Vec::new(),
        index: Vec::new(),
    }
}

fn typed(prefix: &str, nullable: bool) -> Vec<Column> {
    ["timestamp", "uuid", "json"]
        .iter()
        .map(|kind| column(&format!("{prefix}_{kind}"), kind, nullable))
        .collect()
}

/// Applies the steps to a database of its own and returns the column types.
fn applied(steps: &[String]) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let admin: Config = std::env::var("DATABASE_URL")?.parse()?;
    static MADE: AtomicUsize = AtomicUsize::new(0);
    let millis = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    let count = MADE.fetch_add(1, Ordering::Relaxed);
    let name = format!("acloud_schema_{}_{millis}_{count}", std::process::id());
    admin
        .connect(NoTls)?
        .batch_execute(&format!("CREATE DATABASE \"{name}\""))?;
    let run = || -> Result<Vec<(String, String)>, postgres::Error> {
        let mut client = admin.clone().dbname(&name).connect(NoTls)?;
        for step in steps {
            client.batch_execute(step)?;
        }
        let rows = client.query(
            "SELECT column_name::text, data_type::text FROM information_schema.columns
             WHERE table_name = 'event' ORDER BY column_name",
            &[],
        )?;
        Ok(rows.iter().map(|row| (row.get(0), row.get(1))).collect())
    };
    let found = run();
    admin
        .connect(NoTls)?
        .batch_execute(&format!("DROP DATABASE \"{name}\" WITH (FORCE)"))?;
    Ok(found?)
}

#[test]
fn times_uuids_and_json_are_created_and_added_to_filled_tables() -> Result<(), Box<dyn Error>> {
    let first = event(typed("a", false));
    let second = event([typed("a", false), typed("b", false), typed("c", true)].concat());
    let created = sql::render(&changes(&[], std::slice::from_ref(&first)).map_err(problem)?);
    let added = sql::render(&changes(&[first], &[second]).map_err(problem)?);
    let row = "INSERT INTO event (tenant, a_timestamp, a_uuid, a_json)
               VALUES ('t', now(), gen_random_uuid(), '[1]')";

    let found = applied(&[created, row.to_owned(), added])?;

    let kind = |name: &str| found.iter().find(|c| c.0 == name).map(|c| c.1.as_str());
    for prefix in ["a", "b", "c"] {
        let time = kind(&format!("{prefix}_timestamp"));
        assert_eq!(time, Some("timestamp with time zone"));
        assert_eq!(kind(&format!("{prefix}_uuid")), Some("uuid"));
        assert_eq!(kind(&format!("{prefix}_json")), Some("jsonb"));
    }
    Ok(())
}

fn problem(failure: crate::failure::Failure) -> Box<dyn Error> {
    failure.problem.into()
}

fn named(columns: &[&str]) -> Vec<Vec<String>> {
    vec![columns.iter().map(|&c| c.to_owned()).collect()]
}

#[test]
fn a_removed_column_takes_its_keys_and_indexes_along() -> Result<(), Box<dyn Error>> {
    let mut alone = column("b", "i64", false);
    alone.unique = true;
    let mut first = event(vec![column("a", "i64", false), alone]);
    first.unique = named(&["a", "b"]);
    first.index = named(&["b", "a"]);
    let second = event(vec![column("a", "i64", false)]);

    let created = sql::render(&changes(&[], std::slice::from_ref(&first)).map_err(problem)?);
    let removed = sql::render(&changes(&[first], &[second]).map_err(problem)?);
    for text in [&created, &removed] {
        acloud_gate::migration(text).map_err(|refused| refused.message)?;
    }
    let found = applied(&[created, removed])?;

    assert!(found.iter().all(|c| c.0 != "b"));
    Ok(())
}

#[test]
fn long_names_stay_apart() {
    let long = "c".repeat(40);
    let mut table = event(vec![column(&long, "i64", false)]);
    table.index = vec![
        vec![long.clone(), "one".to_owned()],
        vec![long.clone(), "two".to_owned()],
    ];
    let text = sql::render(&[super::Change::CreateTable(table)]);
    let names: std::collections::BTreeSet<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix("CREATE INDEX \""))
        .filter_map(|rest| rest.split('"').next())
        .collect();

    assert_eq!(names.len(), 2, "{text}");
    assert!(names.iter().all(|name| name.len() <= 63));
}

fn migrations_folder(files: &[&str]) -> Result<std::path::PathBuf, Box<dyn Error>> {
    static MADE: AtomicUsize = AtomicUsize::new(0);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let number = MADE.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!("acloud-migrations-{nanos}-{number}"));
    std::fs::create_dir_all(root.join("migrations"))?;
    for file in files {
        std::fs::write(root.join("migrations").join(file), "SELECT 1;")?;
    }
    Ok(root)
}

#[test]
fn a_migration_written_by_hand_keeps_its_number() -> Result<(), Box<dyn Error>> {
    let root = migrations_folder(&["0001_initial.sql", "0002_by_hand.sql", "notes.txt"])?;

    let next = next_number(&root, 1).map_err(problem)?;

    std::fs::remove_dir_all(&root)?;
    assert_eq!(next, 3);
    Ok(())
}

#[test]
fn the_record_still_counts_without_the_files() -> Result<(), Box<dyn Error>> {
    let root = migrations_folder(&[])?;

    let next = next_number(&root, 4).map_err(problem)?;

    std::fs::remove_dir_all(&root)?;
    assert_eq!(next, 5);
    Ok(())
}

#[test]
fn a_number_that_is_there_twice_is_refused() -> Result<(), Box<dyn Error>> {
    let root = migrations_folder(&["0002_by_hand.sql", "2_change.sql"])?;

    let refused = require_distinct(&root).map_err(problem);

    std::fs::remove_dir_all(&root)?;
    let reason = refused.err().ok_or("accepted")?.to_string();
    assert!(reason.contains("0002_by_hand.sql"), "{reason}");
    assert!(reason.contains("2_change.sql"), "{reason}");
    Ok(())
}

#[test]
fn a_column_with_a_person_and_no_mark_is_named() {
    let marked = Column {
        person: Some("goes".to_owned()),
        ..column("owner", "text", false)
    };
    let table = event(vec![
        marked,
        column("author_id", "text", false),
        column("created_by", "text", true),
        column("group_by", "text", false),
        column("title", "text", false),
        column("member", "i64", false),
    ]);

    assert_eq!(unmarked(&[table]), ["event.author_id", "event.created_by"]);
}
