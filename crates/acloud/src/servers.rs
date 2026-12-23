//! Servers of your own, such as one that runs next to a.cloud. Which address
//! it has, the administrator enters; your plugin says what it needs one for.
//!
//! ```ignore
//! for server in servers::list("requests")? {
//!     fetch::get(&server.url("/status")).send()?;
//! }
//! ```

use std::panic::Location;

use crate::{Result, error::at, host};

#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Server {
    pub host: String,
    pub port: u16,
}

impl Server {
    /// The `https` address of `path` on this server.
    pub fn url(&self, path: &str) -> String {
        let path = path.strip_prefix('/').unwrap_or(path);
        format!("https://{}/{path}", self.authority())
    }

    pub(crate) fn authority(&self) -> String {
        authority(&self.host, self.port)
    }
}

pub(crate) fn authority(host: &str, port: u16) -> String {
    match port {
        443 => host.to_owned(),
        port => format!("{host}:{port}"),
    }
}

/// The servers entered for `name`, none until the administrator has.
#[track_caller]
pub fn list(name: &str) -> Result<Vec<Server>> {
    let found = at(host::servers(name), Location::caller())?;
    Ok(found
        .into_iter()
        .map(|(host, port)| Server { host, port })
        .collect())
}
