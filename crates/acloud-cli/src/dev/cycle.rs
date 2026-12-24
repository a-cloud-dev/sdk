use std::collections::HashMap;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use super::report;
use crate::keys::{self, Signer};
use crate::manifest::ENTRY;
use crate::project::Project;
use crate::{Failure, Result, index, listing, messages, package};

const MAX_VERSION: usize = 32;

pub struct Candidate {
    pub digest: String,
    pub fingerprint: String,
    pub files: HashMap<String, Vec<u8>>,
    pub has_ports: bool,
}

fn build(project: &Project) -> Result<()> {
    let program = std::env::current_exe().map_err(|e| messages::cannot_run("acloud-plugin", e))?;
    let output = Command::new(program)
        .arg("--dir")
        .arg(&project.root)
        .arg("build")
        .arg("--quick")
        .output()
        .map_err(|e| messages::cannot_run("acloud-plugin", e))?;
    if output.status.success() {
        return Ok(());
    }
    let shown = report::condensed(&String::from_utf8_lossy(&output.stderr));
    Err(Failure::new(
        shown.strip_prefix("error: ").unwrap_or(&shown).to_owned(),
    ))
}

fn development_version(version: &str) -> String {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis());
    let full = format!("{version}-dev.{stamp}");
    if full.len() <= MAX_VERSION {
        full
    } else {
        format!("dev.{stamp}")
    }
}

fn renamed(manifest: &str, version: &str) -> Result<String> {
    let mut table: toml::Table = manifest.parse().map_err(messages::unreadable_build)?;
    table.insert("version".to_owned(), version.to_owned().into());
    toml::to_string(&table).map_err(messages::unreadable_build)
}

fn has_ports(manifest: &str) -> Result<bool> {
    let table: toml::Table = manifest.parse().map_err(messages::unreadable_build)?;
    let ports = table.get("ports").and_then(toml::Value::as_array);
    Ok(ports.is_some_and(|ports| !ports.is_empty()))
}

pub fn candidate(project: &Project, signer: &Signer, base: &str) -> Result<Candidate> {
    build(project)?;
    let listed = listing::load(project)?;
    let manifest = project.read(&project.output().join("manifest.toml"))?;
    let component_path = project.output().join(ENTRY);
    let component =
        std::fs::read(&component_path).map_err(|e| messages::file(&component_path, e))?;
    let unnamed = package::bytes(project, &manifest, &component, &listed)?;
    let version = development_version(&project.version);
    let manifest = renamed(&manifest, &version)?;
    let bytes = package::bytes(project, &manifest, &component, &listed)?;
    let place = format!("{}/{version}", project.name);
    let file = format!("{place}/{}", package::file_name(&project.name, &version));
    let entry = index::entry(&bytes, signer, &format!("{base}/{file}"), "")?;
    let text = index::document(std::slice::from_ref(&entry.value), signer)?;
    let mut files: HashMap<String, Vec<u8>> = entry
        .artwork
        .into_iter()
        .map(|art| (format!("{place}/{}", art.path), art.bytes))
        .collect();
    files.insert(
        "index.json.sig".to_owned(),
        signer.sign(text.as_bytes()).into(),
    );
    files.insert("index.json".to_owned(), text.into_bytes());
    let digest = keys::sha256(&bytes);
    files.insert(file, bytes);
    Ok(Candidate {
        digest,
        fingerprint: keys::sha256(&unnamed),
        files,
        has_ports: has_ports(&manifest)?,
    })
}

pub fn nothing(signer: &Signer) -> Result<HashMap<String, Vec<u8>>> {
    let text = index::document(&[], signer)?;
    Ok(HashMap::from([
        (
            "index.json.sig".to_owned(),
            signer.sign(text.as_bytes()).into(),
        ),
        ("index.json".to_owned(), text.into_bytes()),
    ]))
}

#[cfg(test)]
mod tests {
    use super::has_ports;

    #[test]
    fn a_plugin_with_a_port_is_told_from_one_without() {
        let with = "name = \"bell\"\n[[ports]]\nname = \"door\"\nport = 7501\n";

        assert!(has_ports(with).is_ok_and(|found| found));
        assert!(has_ports("name = \"notes\"").is_ok_and(|found| !found));
    }
}
