use std::error::Error;
use std::time::{SystemTime, UNIX_EPOCH};

use postgres::{Config, NoTls};

use super::{Column, Table, changes, sql};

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

fn event(columns: Vec<Column>) -> Table {
    Table {
        name: "event".to_owned(),
        columns,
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
    let millis = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    let name = format!("acloud_schema_{}_{millis}", std::process::id());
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
