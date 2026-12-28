use std::path::{Path, PathBuf};

use crate::{Result, messages};

/// The plugin in a folder. Its name and version are in Cargo.toml.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub root: PathBuf,
    pub name: String,
    pub version: String,
}

pub use acloud_peers::valid_name;

fn field(package: &toml::Table, name: &str) -> Result<String> {
    package
        .get(name)
        .and_then(toml::Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(str::to_owned)
        .ok_or_else(|| messages::missing_field(name))
}

pub(crate) fn is_version(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() == 3 && version.len() <= 32 && parts.iter().all(|part| part.parse::<u64>().is_ok())
}

impl Project {
    pub fn open(root: &Path) -> Result<Self> {
        let manifest = root.join("Cargo.toml");
        let text = std::fs::read_to_string(&manifest).map_err(|_| messages::not_a_plugin(root))?;
        let table: toml::Table = text
            .parse()
            .map_err(|error| messages::file(&manifest, error))?;
        let package = table
            .get("package")
            .and_then(toml::Value::as_table)
            .ok_or_else(|| messages::not_a_plugin(root))?;
        let name = field(package, "name")?;
        if !valid_name(&name) {
            return Err(messages::bad_name(&name));
        }
        let version = field(package, "version")?;
        if !is_version(&version) {
            return Err(messages::bad_version(&version));
        }
        Ok(Self {
            root: root.to_path_buf(),
            name,
            version,
        })
    }

    /// The first of `authors` in Cargo.toml without the address, or nothing.
    pub fn author(&self) -> String {
        let text = std::fs::read_to_string(self.root.join("Cargo.toml")).unwrap_or_default();
        let table: toml::Table = text.parse().unwrap_or_default();
        let first = table
            .get("package")
            .and_then(|package| package.get("authors"))
            .and_then(toml::Value::as_array)
            .and_then(|authors| authors.first())
            .and_then(toml::Value::as_str)
            .unwrap_or_default();
        let name = first.split_once('<').map_or(first, |(name, _)| name);
        name.trim().to_owned()
    }

    /// Where `acloud-plugin build` puts its files.
    pub fn output(&self) -> PathBuf {
        self.root.join("target").join("acloud")
    }

    pub fn write(&self, path: &Path, bytes: &[u8]) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| messages::file(parent, error))?;
        }
        std::fs::write(path, bytes).map_err(|error| messages::file(path, error))
    }

    pub fn read(&self, path: &Path) -> Result<String> {
        std::fs::read_to_string(path).map_err(|error| messages::file(path, error))
    }
}
