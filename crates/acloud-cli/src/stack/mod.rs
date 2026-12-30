pub mod certificate;
mod database;
mod docker;
mod local;
pub mod secrets;

use std::time::{Duration, Instant};

use crate::manifest::min_acloud;
use crate::messages::stack as messages;
use crate::{Result, stop};

pub use database::Database;
use docker::Kind;
use secrets::Secrets;

pub const SERVER_IMAGE: &str = concat!("ghcr.io/a-cloud-dev/a.cloud:", min_acloud!());
const DATABASE_IMAGE: &str =
    "postgres:17-alpine@sha256:f2febad71654f3a3a0585a140ec675e31956eb6503418d72f81e5b9a59350ef8";
const PATIENCE: Duration = Duration::from_secs(120);
const PAUSE: Duration = Duration::from_millis(300);

pub struct Stack {
    name: String,
}

pub struct Reach {
    pub bind: String,
    pub host: String,
}

fn prefix() -> String {
    std::env::var("ACLOUD_DEV_PREFIX").unwrap_or_else(|_| "acloud-dev-".to_owned())
}

pub fn wait_for(what: &str, mut ready: impl FnMut() -> Result<bool>) -> Result<()> {
    let started = Instant::now();
    while !ready()? {
        if stop::requested() {
            return Err(messages::interrupted());
        }
        if started.elapsed() > PATIENCE {
            return Err(messages::never_ready(what));
        }
        std::thread::sleep(PAUSE);
    }
    Ok(())
}

impl Stack {
    pub fn new(plugin: &str) -> Result<Self> {
        docker::require()?;
        Ok(Self {
            name: format!("{}{plugin}", prefix()),
        })
    }

    fn database_name(&self) -> String {
        format!("{}-db", self.name)
    }

    fn server_name(&self) -> String {
        format!("{}-server", self.name)
    }

    fn data_volume(&self) -> String {
        format!("{}-data", self.name)
    }

    fn database_volume(&self) -> String {
        format!("{}-db-files", self.name)
    }

    fn label(&self) -> String {
        format!("{}={}", docker::LABEL, self.name)
    }

    fn create_database(&self, secrets: &Secrets) -> Result<()> {
        let (name, volume) = (self.database_name(), self.database_volume());
        docker::pull_if_missing(DATABASE_IMAGE)?;
        docker::ensure(Kind::Volume, &volume, &self.label())?;
        let files = format!("{volume}:/var/lib/postgresql/data");
        let label = self.label();
        let arguments = [
            "run",
            "--detach",
            "--name",
            &name,
            "--label",
            &label,
            "--network",
            &self.name,
            "--network-alias",
            "db",
            "--publish",
            "127.0.0.1::5432",
            "--volume",
            &files,
            "--env",
            "POSTGRES_USER=acloud",
            "--env",
            "POSTGRES_DB=acloud",
            "--env",
            "POSTGRES_PASSWORD",
            DATABASE_IMAGE,
        ];
        let hidden = [("POSTGRES_PASSWORD", secrets.database.as_str())];
        docker::succeed(&arguments, &hidden).map(drop)
    }

    pub fn database(&self, secrets: &Secrets) -> Result<u16> {
        docker::ensure(Kind::Network, &self.name, &self.label())?;
        let name = self.database_name();
        if docker::exists(Kind::Container, &name, &self.label())? {
            docker::succeed(&["start", &name], &[])?;
        } else {
            self.create_database(secrets)?;
        }
        wait_for("PostgreSQL", || {
            let check = [
                "exec",
                &name,
                "pg_isready",
                "-U",
                "acloud",
                "-h",
                "127.0.0.1",
            ];
            Ok(docker::run(&check, &[])?.status.success())
        })?;
        let published = docker::succeed(&["port", &name, "5432"], &[])?;
        published
            .lines()
            .next()
            .and_then(|line| line.rsplit_once(':'))
            .and_then(|(_, port)| port.trim().parse().ok())
            .ok_or_else(|| messages::docker_failed("no port for PostgreSQL"))
    }

    pub fn reach(&self) -> Result<Reach> {
        docker::ensure(Kind::Network, &self.name, &self.label())?;
        let bind = if cfg!(target_os = "linux") {
            docker::gateway(&self.name)?
        } else {
            "127.0.0.1".to_owned()
        };
        Ok(Reach {
            bind,
            host: "host.docker.internal".to_owned(),
        })
    }

    pub fn image() -> Result<String> {
        if let Ok(chosen) = std::env::var("ACLOUD_DEV_IMAGE") {
            docker::pull_if_missing(&chosen)?;
            return Ok(chosen);
        }
        docker::pull_if_missing(SERVER_IMAGE)?;
        docker::require_version(SERVER_IMAGE)?;
        Ok(SERVER_IMAGE.to_owned())
    }

    pub fn server(&self, image: &str, port: u16, secrets: &Secrets) -> Result<()> {
        let name = self.server_name();
        if docker::exists(Kind::Container, &name, &self.label())? {
            docker::succeed(&["rm", "--force", &name], &[])?;
        }
        docker::ensure(Kind::Volume, &self.data_volume(), &self.label())?;
        let label = self.label();
        let publish = format!("127.0.0.1:{port}:8080");
        let files = format!("{}:/data", self.data_volume());
        let url = format!("APP_URL=http://127.0.0.1:{port}");
        let database = format!("postgres://acloud:{}@db:5432/acloud", secrets.database);
        let host = if cfg!(target_os = "linux") {
            Some(format!(
                "host.docker.internal:{}",
                docker::gateway(&self.name)?
            ))
        } else {
            None
        };
        let mut arguments = vec!["run", "--detach", "--init", "--name", &name];
        arguments.extend(["--label", &label, "--network", &self.name]);
        arguments.extend(["--publish", &publish, "--volume", &files]);
        arguments.extend(["--env", "DATABASE_URL", "--env", &url]);
        if let Some(host) = &host {
            arguments.extend(["--add-host", host]);
        }
        arguments.extend([image, "serve"]);
        docker::succeed(&arguments, &[("DATABASE_URL", &database)]).map(drop)
    }

    pub fn follow_server(&self) -> Result<std::process::Child> {
        docker::follow(&self.server_name())
    }

    pub fn server_alive(&self) -> Result<()> {
        let name = self.server_name();
        let state = [
            "container",
            "inspect",
            "--format",
            "{{.State.Running}}",
            &name,
        ];
        if docker::succeed(&state, &[])?.trim() == "true" {
            return Ok(());
        }
        let logs = docker::run(&["logs", "--tail", "8", &name], &[])?;
        let shown = String::from_utf8_lossy(&logs.stderr).into_owned()
            + &String::from_utf8_lossy(&logs.stdout);
        Err(messages::server_stopped(shown.trim()))
    }

    pub fn stop(&self) -> Result<()> {
        for name in [self.server_name(), self.database_name()] {
            if docker::exists(Kind::Container, &name, &self.label())? {
                docker::succeed(&["stop", &name], &[])?;
            }
        }
        Ok(())
    }

    pub fn remove(&self) -> Result<()> {
        let parts = [
            (Kind::Container, self.server_name()),
            (Kind::Container, self.database_name()),
            (Kind::Volume, self.data_volume()),
            (Kind::Volume, self.database_volume()),
            (Kind::Network, self.name.clone()),
        ];
        for (kind, name) in &parts {
            docker::exists(*kind, name, &self.label())?;
        }
        for (kind, name) in &parts {
            if docker::exists(*kind, name, &self.label())? {
                docker::remove(*kind, name)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::SERVER_IMAGE;
    use crate::manifest::{MIN_ACLOUD, NEWER};

    #[test]
    fn dev_starts_an_a_cloud_that_takes_what_is_built() {
        let numbers = |version: &str| -> Vec<u32> {
            version.split('.').filter_map(|n| n.parse().ok()).collect()
        };
        let started = SERVER_IMAGE.rsplit_once(':').map_or("", |(_, tag)| tag);
        let newer = NEWER.iter().map(|(_, _, version)| *version);

        for needed in std::iter::once(MIN_ACLOUD).chain(newer) {
            assert!(numbers(started) >= numbers(needed), "{started} < {needed}");
        }
    }

    #[test]
    fn the_guide_names_the_image_that_dev_starts() {
        let guide = include_str!("../../../../guide/README.md");
        assert!(
            guide.contains(&format!("`{SERVER_IMAGE}`")),
            "name {SERVER_IMAGE} in guide/README.md"
        );
        assert_eq!(guide.matches("ghcr.io/a-cloud-dev/a.cloud:").count(), 1);
    }
}
