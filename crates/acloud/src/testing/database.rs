use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use postgres::{Client, Config, NoTls};

use crate::{Error, Result};

const TENANT: &str = "test";

pub(super) struct Database {
    admin: Config,
    name: String,
    /// Whether it is removed with this value.
    owned: bool,
}

/// Where a database is, to connect to it from elsewhere.
pub(super) struct Address {
    admin: Config,
    name: String,
}

impl Address {
    pub(super) fn borrowed(&self) -> Database {
        Database {
            admin: self.admin.clone(),
            name: self.name.clone(),
            owned: false,
        }
    }
}

fn broken(what: &str, error: impl std::fmt::Display) -> Error {
    Error::internal(format_args!("{what}: {error}"))
}

fn unique_name() -> String {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let millis = now.map_or(0, |since| since.as_millis());
    let next = NEXT.fetch_add(1, Ordering::Relaxed);
    format!("acloud_test_{}_{millis}_{next}", std::process::id())
}

fn migrations(plugin_dir: &Path) -> Result<Vec<PathBuf>> {
    let directory = plugin_dir.join("migrations");
    if !directory.is_dir() {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "sql") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

impl Database {
    pub(super) fn create(plugin_dir: &Path) -> Result<Self> {
        let url = std::env::var("DATABASE_URL")
            .map_err(|_| Error::internal("set DATABASE_URL to a PostgreSQL address"))?;
        let admin: Config = url.parse().map_err(|error| broken("DATABASE_URL", error))?;
        let name = unique_name();
        admin
            .connect(NoTls)
            .and_then(|mut client| client.batch_execute(&format!("CREATE DATABASE \"{name}\"")))
            .map_err(|error| broken("cannot create a test database", error))?;
        let database = Self {
            admin,
            name,
            owned: true,
        };
        database.migrate(plugin_dir)?;
        Ok(database)
    }

    pub(super) fn address(&self) -> Address {
        Address {
            admin: self.admin.clone(),
            name: self.name.clone(),
        }
    }

    pub(super) fn name(&self) -> &str {
        &self.name
    }

    pub(super) fn connect(&self) -> Result<Client> {
        let mut config = self.admin.clone();
        config.dbname(&self.name);
        let mut client = config
            .connect(NoTls)
            .map_err(|error| broken("cannot connect", error))?;
        client
            .batch_execute("SET statement_timeout = '10s'")
            .map_err(|error| broken("cannot prepare the connection", error))?;
        Ok(client)
    }

    fn migrate(&self, plugin_dir: &Path) -> Result<()> {
        let mut client = self.connect()?;
        for file in migrations(plugin_dir)? {
            let statements = std::fs::read_to_string(&file)?;
            acloud_gate::migration(&statements).map_err(|reason| {
                broken(
                    &format!("{} is refused by the server", file.display()),
                    reason,
                )
            })?;
            client.batch_execute(&statements).map_err(|error| {
                let reason = error.as_db_error().map(|found| found.message().to_owned());
                broken(
                    &format!("{} failed", file.display()),
                    reason.unwrap_or_default(),
                )
            })?;
        }
        check_expressions(&mut client)?;
        set_tenant(&mut client).map_err(|error| broken("cannot prepare tables", error))
    }
}

/// Defaults and checks as the database stored them, which the server reads too.
fn check_expressions(client: &mut Client) -> Result<()> {
    let unread = |error| broken("cannot read the tables", error);
    let found = client
        .query(acloud_gate::STORED_EXPRESSIONS, &[&"public"])
        .map_err(unread)?;
    for row in found {
        let expression: String = row.try_get(0).map_err(unread)?;
        acloud_gate::expression(&expression)
            .map_err(|reason| broken("the server refuses a table", reason))?;
    }
    Ok(())
}

fn set_tenant(client: &mut Client) -> std::result::Result<(), postgres::Error> {
    let tables = client.query(
        "SELECT table_name::text FROM information_schema.columns
         WHERE table_schema = 'public' AND column_name = 'tenant'",
        &[],
    )?;
    for table in tables {
        let name: String = table.get(0);
        client.batch_execute(&format!(
            "ALTER TABLE \"{name}\" ALTER COLUMN tenant SET DEFAULT '{TENANT}'"
        ))?;
    }
    Ok(())
}

impl Drop for Database {
    fn drop(&mut self) {
        if !self.owned {
            return;
        }
        let statement = format!("DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)", self.name);
        let dropped = self
            .admin
            .connect(NoTls)
            .and_then(|mut client| client.batch_execute(&statement));
        if let Err(error) = dropped {
            eprintln!("the test database {} was not removed: {error}", self.name);
        }
    }
}
