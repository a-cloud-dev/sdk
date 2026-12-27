use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::build::Bench;
use crate::keys::{self, Signer};
use crate::project::Project;
use crate::{Result, commands, index, listing, messages, package};

const MAX_VERSION: usize = 32;

pub struct Candidate {
    pub digest: String,
    pub fingerprint: String,
    pub files: HashMap<String, Vec<u8>>,
    pub has_ports: bool,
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

/// What the plugin does, whatever its version is called.
fn fingerprint(files: &[(String, Vec<u8>)]) -> String {
    let digests: Vec<String> = files
        .iter()
        .map(|(path, bytes)| format!("{path} {}", keys::sha256(bytes)))
        .collect();
    keys::sha256(digests.join("\n").as_bytes())
}

pub fn candidate(
    project: &Project,
    bench: &mut Bench,
    signer: &Signer,
    base: &str,
) -> Result<Candidate> {
    let output = commands::build(project, bench)?;
    let listed = listing::load(project)?;
    let (manifest, component) = (&output.manifest, &output.built.component);
    let mut packed = package::contents(project, manifest, component, &listed)?;
    let fingerprint = fingerprint(&packed);
    let version = development_version(&project.version);
    packed[0].1 = renamed(manifest, &version)?.into_bytes();
    let bytes = package::packed(project, &packed)?;
    let place = format!("{}/{version}", project.name);
    let file = format!("{place}/{}", package::file_name(&project.name, &version));
    let packed = packed.into_iter().collect();
    let entry = index::entry(&bytes, &packed, signer, &format!("{base}/{file}"), "")?;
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
        fingerprint,
        files,
        has_ports: has_ports(&output.manifest)?,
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
