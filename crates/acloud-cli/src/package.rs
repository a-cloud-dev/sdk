use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use crate::listing::Listing;
use crate::manifest::{ENTRY, Manifest};
use crate::messages::finish;
use crate::project::Project;
use crate::surfaces::Asset;
use crate::{
    Result, keys, licences, messages, openers, origin, package_files, schema, surfaces, tools,
};

const MAX_PACKAGE_BYTES: usize = 64 * 1024 * 1024;
/// What a.cloud unpacks at most: 128 MiB of assets and files the plugin reads, 48 MiB of the rest and the headers.
const MAX_UNPACKED_BYTES: u64 = 180 * 1024 * 1024;

fn migrations(project: &Project) -> Result<Vec<PathBuf>> {
    let directory = schema::directory(&project.root);
    if !directory.is_dir() {
        return Ok(Vec::new());
    }
    let entries = std::fs::read_dir(&directory).map_err(|e| messages::file(&directory, e))?;
    let mut files = Vec::new();
    for entry in entries {
        let path = entry.map_err(|e| messages::file(&directory, e))?.path();
        if path.extension().is_some_and(|extension| extension == "sql") {
            require_name(&path)?;
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

fn require_name(path: &Path) -> Result<()> {
    let is_named = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .and_then(|stem| stem.split_once('_'))
        .is_some_and(|(number, name)| {
            !number.is_empty()
                && number.bytes().all(|b| b.is_ascii_digit())
                && !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
        });
    if is_named {
        Ok(())
    } else {
        let name = path.display().to_string();
        Err(messages::bad_migration_name(&name))
    }
}

fn append(archive: &mut tar::Builder<Vec<u8>>, path: &str, bytes: &[u8]) -> std::io::Result<()> {
    let mut header = tar::Header::new_gnu();
    header.set_size(bytes.len() as u64);
    header.set_mode(0o644);
    header.set_cksum();
    archive.append_data(&mut header, path, bytes)
}

fn archive(files: &[(String, Vec<u8>)]) -> std::io::Result<Vec<u8>> {
    let mut archive = tar::Builder::new(Vec::new());
    for (path, bytes) in files {
        append(&mut archive, path, bytes)?;
    }
    zstd::encode_all(archive.into_inner()?.as_slice(), 3)
}

const PAGE_FILES: [&str; 2] = ["page.js", "page.json"];

/// What the build made: the plugin itself and, if it has one, its page.
fn built(project: &Project, manifest: &str, component: &[u8]) -> Result<Vec<(String, Vec<u8>)>> {
    let mut files = vec![
        ("manifest.toml".to_owned(), manifest.as_bytes().to_vec()),
        (ENTRY.to_owned(), component.to_vec()),
    ];
    if project.root.join("page").join("index.tsx").is_file() {
        for name in PAGE_FILES {
            let path = project.output().join(name);
            let bytes = std::fs::read(&path).map_err(|e| messages::file(&path, e))?;
            files.push((format!("page/{name}"), bytes));
        }
    }
    for input in tools::files(manifest)? {
        let path = project.output().join(&input);
        let bytes = std::fs::read(&path).map_err(|e| messages::file(&path, e))?;
        files.push((input, bytes));
    }
    Ok(files)
}

/// The files in `assets/` that new files start from.
fn templates(manifest: &str) -> Result<BTreeSet<String>> {
    let read: Manifest = toml::from_str(manifest).map_err(messages::unreadable_build)?;
    let files = read.creates.iter();
    Ok(files
        .map(|one| openers::template_file(&one.template))
        .collect())
}

/// What the surfaces load and what the plugin reads itself.
pub(crate) fn carried(project: &Project, listed: &[&str]) -> Result<Vec<Asset>> {
    let mut carried = surfaces::assets(project, listed)?;
    carried.extend(package_files::brought(project)?);
    surfaces::require_sizes(project, &carried)?;
    Ok(carried)
}

/// Every file of the package, the manifest first.
pub fn contents(
    project: &Project,
    manifest: &str,
    component: &[u8],
    listing: &Listing,
) -> Result<Vec<(String, Vec<u8>)>> {
    let mut files = built(project, manifest, component)?;
    for path in migrations(project)? {
        let bytes = std::fs::read(&path).map_err(|e| messages::file(&path, e))?;
        let name = path.file_name().and_then(|name| name.to_str());
        files.push((format!("migrations/{}", name.unwrap_or_default()), bytes));
    }
    for file in listing.files() {
        let path = project.root.join(file);
        let bytes = std::fs::read(&path).map_err(|e| messages::file(&path, e))?;
        files.push((file.to_owned(), bytes));
    }
    let templates = templates(manifest)?;
    let mut listed = listing.files();
    for template in &templates {
        if !listed.contains(&template.as_str()) {
            let path = project.root.join(template);
            let bytes = std::fs::read(&path).map_err(|e| messages::file(&path, e))?;
            files.push((template.clone(), bytes));
            listed.push(template);
        }
    }
    for asset in carried(project, &listed)? {
        let bytes = std::fs::read(&asset.source).map_err(|e| messages::file(&asset.source, e))?;
        files.push((asset.path, bytes));
    }
    Ok(files)
}

/// The package that is handed out: with the licences of everything in it.
pub fn released(
    project: &Project,
    manifest: &str,
    component: &[u8],
    listing: &Listing,
) -> Result<Vec<u8>> {
    let mut files = contents(project, manifest, component, listing)?;
    let mut brought = surfaces::brought(project)?;
    let data = package_files::brought(project)?;
    brought.extend(data.into_iter().map(|file| file.source));
    let licences = licences::files(project, &brought)?;
    files.extend(licences);
    origin::require_untold(files.iter().map(|(path, bytes)| (path, bytes)))?;
    packed(project, &files)
}

pub fn packed(project: &Project, files: &[(String, Vec<u8>)]) -> Result<Vec<u8>> {
    let bytes = archive(files).map_err(|e| messages::file(&project.output(), e))?;
    if bytes.len() > MAX_PACKAGE_BYTES {
        return Err(messages::package_too_large(bytes.len(), MAX_PACKAGE_BYTES));
    }
    Ok(bytes)
}

fn is_plain(path: &Path) -> bool {
    let mut parts = path.components();
    path.is_relative() && parts.all(|part| matches!(part, Component::Normal(_)))
}

fn entries(package: &[u8]) -> std::io::Result<BTreeMap<String, Vec<u8>>> {
    let unpacked = zstd::Decoder::new(package)?.take(MAX_UNPACKED_BYTES);
    let mut found = BTreeMap::new();
    for entry in tar::Archive::new(unpacked).entries()? {
        let mut entry = entry?;
        let path = entry.path()?.into_owned();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        let name = path.display().to_string();
        let is_file = entry.header().entry_type().is_file();
        if !is_file || !is_plain(&path) || found.insert(name.clone(), bytes).is_some() {
            return Err(std::io::Error::other(format!(
                "{name} must not be in a package"
            )));
        }
    }
    Ok(found)
}

/// Reads the file of a package, unless it is larger than one can be.
pub(crate) fn load(path: &Path) -> Result<Vec<u8>> {
    let size = std::fs::metadata(path).map_err(|e| messages::file(path, e))?;
    let size = usize::try_from(size.len()).unwrap_or(usize::MAX);
    if size > MAX_PACKAGE_BYTES {
        return Err(messages::package_too_large(size, MAX_PACKAGE_BYTES));
    }
    std::fs::read(path).map_err(|e| messages::file(path, e))
}

pub fn unpack(package: &[u8]) -> Result<BTreeMap<String, Vec<u8>>> {
    entries(package).map_err(messages::unreadable_build)
}

pub fn file_name(name: &str, version: &str) -> String {
    format!("{name}-{version}.acpkg")
}

fn sign(project: &Project, path: &Path, bytes: &[u8]) -> Result<()> {
    let signature = path.with_extension("acpkg.sig");
    match keys::existing()? {
        Some(signer) => project.write(&signature, signer.sign(bytes).as_bytes()),
        None if signature.exists() => {
            std::fs::remove_file(&signature).map_err(|e| messages::file(&signature, e))
        }
        None => Ok(()),
    }
}

/// Signs a package made before. It never creates a key.
pub fn sign_finished(path: &Path) -> Result<PathBuf> {
    if path
        .extension()
        .is_none_or(|extension| extension != "acpkg")
    {
        return Err(finish::not_a_package(path));
    }
    let signer = keys::existing()?.ok_or_else(finish::no_key)?;
    let bytes = std::fs::read(path).map_err(|e| messages::file(path, e))?;
    let signature = path.with_extension("acpkg.sig");
    std::fs::write(&signature, signer.sign(&bytes)).map_err(|e| messages::file(&signature, e))?;
    Ok(signature)
}

pub fn write(
    project: &Project,
    manifest: &str,
    component: &[u8],
    listing: &Listing,
) -> Result<PathBuf> {
    let bytes = released(project, manifest, component, listing)?;
    let name = file_name(&project.name, &project.version);
    let path = project.output().join(name);
    project.write(&path, &bytes)?;
    sign(project, &path, &bytes)?;
    Ok(path)
}
