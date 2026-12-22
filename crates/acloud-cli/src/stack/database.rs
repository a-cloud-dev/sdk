//! The PostgreSQL a plugin is tried against: the one named, else one of this
//! computer, else one in Docker.

use super::Stack;
use super::local::{self, Cluster};
use super::secrets::Secrets;
use crate::messages::stack as messages;
use crate::{Result, stop};

pub enum Database {
    Named(String),
    Local(Cluster, String),
    Container(Stack, String),
}

impl Database {
    /// `purpose` keeps the data of `dev` and of `test` apart.
    pub fn open(plugin: &str, purpose: &str, secrets: &Secrets) -> Result<Self> {
        if let Ok(url) = std::env::var("DATABASE_URL") {
            return Ok(Self::Named(url));
        }
        if let Some(programs) = local::programs() {
            let password = secrets.folder.join("database-password");
            let cluster = Cluster::start(programs, &secrets.folder, purpose, &password)?;
            let url = cluster.url(&secrets.database);
            return Ok(Self::Local(cluster, url));
        }
        let stack = Stack::new(plugin).map_err(|why| {
            if stop::requested() {
                why
            } else {
                messages::no_database(&why)
            }
        })?;
        let port = stack.database(secrets)?;
        let url = format!(
            "postgres://acloud:{}@127.0.0.1:{port}/postgres",
            secrets.database
        );
        Ok(Self::Container(stack, url))
    }

    pub fn url(&self) -> &str {
        match self {
            Self::Named(url) | Self::Local(_, url) | Self::Container(_, url) => url,
        }
    }
}
