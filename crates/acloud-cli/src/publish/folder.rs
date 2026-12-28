use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::keys::Signer;
use crate::messages::finish as messages;
use crate::{Result, index, messages as general};

const INDEX: &str = "index.json";
const SIGNATURE: &str = "index.json.sig";

pub struct Folder {
    root: PathBuf,
    packages: Vec<Value>,
}

fn read(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).map_err(|error| general::file(path, error))
}

fn packages(root: &Path, signer: &Signer) -> Result<Vec<Value>> {
    let bytes = read(&root.join(INDEX))?;
    let signature = std::fs::read_to_string(root.join(SIGNATURE)).unwrap_or_default();
    if !signer.signed(&bytes, &signature) {
        return Err(messages::foreign_folder(root));
    }
    let mut index: Value =
        serde_json::from_slice(&bytes).map_err(|_| messages::foreign_folder(root))?;
    match index["packages"].take() {
        Value::Array(packages) => Ok(packages),
        _ => Err(messages::foreign_folder(root)),
    }
}

fn replace(path: &Path, bytes: &[u8]) -> Result<()> {
    let temporary = path.with_extension("new");
    std::fs::write(&temporary, bytes)
        .and_then(|()| std::fs::rename(&temporary, path))
        .map_err(|error| general::file(path, error))
}

impl Folder {
    pub fn open(root: &Path, signer: &Signer) -> Result<Self> {
        let packages = if root.join(INDEX).exists() {
            packages(root, signer)?
        } else {
            Vec::new()
        };
        Ok(Self {
            root: root.to_path_buf(),
            packages,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn published(&self, plugin: &str) -> Option<&str> {
        self.packages
            .iter()
            .find(|entry| entry["id"] == plugin)
            .and_then(|entry| entry["version"].as_str())
    }

    /// Version and digest of what the index offers.
    pub fn last(&self, plugin: &str) -> Option<(&str, &str)> {
        let entry = self.packages.iter().find(|entry| entry["id"] == plugin)?;
        entry["version"].as_str().zip(entry["sha256"].as_str())
    }

    pub fn address(&self) -> Option<String> {
        self.packages.iter().find_map(|entry| {
            let id = entry["id"].as_str()?;
            let version = entry["version"].as_str()?;
            let download = entry["downloadUrl"].as_str()?;
            let marker = format!("{id}/{version}/");
            download.rfind(&marker).map(|at| download[..at].to_owned())
        })
    }

    pub fn put(&mut self, plugin: &str, entry: Value) {
        let mut packages: Vec<Value> = self
            .packages
            .iter()
            .filter(|found| found["id"] != plugin)
            .cloned()
            .collect();
        packages.push(entry);
        packages.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
        self.packages = packages;
    }

    pub fn save(&self, signer: &Signer) -> Result<()> {
        let text = index::document(&self.packages, signer)?;
        std::fs::create_dir_all(&self.root).map_err(|e| general::file(&self.root, e))?;
        replace(
            &self.root.join(SIGNATURE),
            signer.sign(text.as_bytes()).as_bytes(),
        )?;
        replace(&self.root.join(INDEX), text.as_bytes())
    }
}
