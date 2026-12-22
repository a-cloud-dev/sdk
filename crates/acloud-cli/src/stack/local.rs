//! A PostgreSQL of this computer, started for one plugin and kept in the
//! folder of its secrets. It needs no Docker and no password of yours.

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::messages::stack as messages;
use crate::{Result, messages as general};

/// Names the folder with `initdb`, instead of looking for one.
const CHOSEN: &str = "ACLOUD_POSTGRES_BIN";
const DEBIAN: &str = "/usr/lib/postgresql";
const ELSEWHERE: [&str; 2] = [
    "/opt/homebrew/opt/libpq/bin",
    "/Applications/Postgres.app/Contents/Versions/latest/bin",
];
const USER: &str = "acloud";

pub struct Cluster {
    programs: PathBuf,
    data: PathBuf,
    port: u16,
}

fn holds_server(folder: &Path) -> bool {
    folder.join("initdb").is_file() && folder.join("pg_ctl").is_file()
}

/// The folder with the programs of PostgreSQL, if this computer has them.
pub fn programs() -> Option<PathBuf> {
    if let Some(chosen) = std::env::var_os(CHOSEN) {
        return Some(PathBuf::from(chosen)).filter(|folder| holds_server(folder));
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut versions: Vec<PathBuf> = std::fs::read_dir(DEBIAN)
        .into_iter()
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.path().join("bin")))
        .collect();
    versions.sort_by(|a, b| b.cmp(a));
    std::env::split_paths(&path)
        .chain(versions)
        .chain(ELSEWHERE.map(PathBuf::from))
        .find(|folder| holds_server(folder))
}

fn run(program: &Path, arguments: &[&str], data: &Path) -> Result<bool> {
    Command::new(program)
        .arg("-D")
        .arg(data)
        .args(arguments)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .map_err(|e| general::cannot_run(&program.display().to_string(), e))
}

impl Cluster {
    /// Starts the PostgreSQL in `folder/name`, creating it the first time.
    /// `password` is a file that holds its password.
    pub fn start(programs: PathBuf, folder: &Path, name: &str, password: &Path) -> Result<Self> {
        let data = folder.join(name);
        let log = folder.join(format!("{name}.log"));
        if !data.join("PG_VERSION").is_file() {
            let pwfile = format!("--pwfile={}", password.display());
            let arguments = [
                "--username",
                USER,
                "--auth=scram-sha-256",
                &pwfile,
                "--encoding=UTF8",
                "--locale=C",
            ];
            if !run(&programs.join("initdb"), &arguments, &data)? {
                return Err(messages::local_database_failed(&log));
            }
        }
        let control = programs.join("pg_ctl");
        if run(&control, &["status"], &data)? {
            run(&control, &["stop", "-m", "fast", "-w"], &data)?;
        }
        let port = TcpListener::bind("127.0.0.1:0")
            .and_then(|found| found.local_addr())
            .map_err(messages::no_port)?
            .port();
        let options =
            format!("-p {port} -c listen_addresses=127.0.0.1 -c unix_socket_directories=");
        let log_path = log.display().to_string();
        let arguments = ["start", "-w", "-l", &log_path, "-o", &options];
        if !run(&control, &arguments, &data)? {
            return Err(messages::local_database_failed(&log));
        }
        Ok(Self {
            programs,
            data,
            port,
        })
    }

    pub fn url(&self, password: &str) -> String {
        format!(
            "postgres://{USER}:{password}@127.0.0.1:{}/postgres",
            self.port
        )
    }
}

impl Drop for Cluster {
    fn drop(&mut self) {
        let control = self.programs.join("pg_ctl");
        if !matches!(
            run(&control, &["stop", "-m", "fast", "-w"], &self.data),
            Ok(true)
        ) {
            eprintln!("PostgreSQL in {} could not be stopped", self.data.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use postgres::{Client, NoTls};

    use super::{Cluster, programs};

    type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn a_cluster_keeps_its_rows_and_stops_when_dropped() -> TestResult {
        let folder = std::env::temp_dir().join(format!("acloud-cluster-{}", std::process::id()));
        std::fs::create_dir_all(&folder)?;
        let password = folder.join("password");
        std::fs::write(&password, "s3cret-of-a-test")?;
        let found = programs().ok_or("this test needs the programs of PostgreSQL")?;
        let start = || Cluster::start(found.clone(), &folder, "db", &password);

        let first = start()?;
        let url = first.url("s3cret-of-a-test");
        Client::connect(&url, NoTls)?.batch_execute("CREATE TABLE kept (n int)")?;
        drop(first);
        assert!(Client::connect(&url, NoTls).is_err());
        let again = start()?;
        Client::connect(&again.url("s3cret-of-a-test"), NoTls)?.batch_execute("TABLE kept")?;
        drop(again);

        std::fs::remove_dir_all(&folder)?;
        Ok(())
    }
}
