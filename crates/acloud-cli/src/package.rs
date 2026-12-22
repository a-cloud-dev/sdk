//! The single file that is published: manifest, plugin, migrations and the files
//! the catalog shows. It is not signed.

use std::path::{Path, PathBuf};

use crate::listing::Listing;
use crate::manifest::ENTRY;
use crate::project::Project;
use crate::{Result, messages, schema};

const MAX_PACKAGE_BYTES: usize = 16 * 1024 * 1024;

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

/// Writes the package and returns where it is.
pub fn write(
    project: &Project,
    manifest: &str,
    component: &[u8],
    listing: &Listing,
) -> Result<PathBuf> {
    let mut files = vec![
        ("manifest.toml".to_owned(), manifest.as_bytes().to_vec()),
        (ENTRY.to_owned(), component.to_vec()),
    ];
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
    let name = format!("{}-{}.acpkg", project.name, project.version);
    let path = project.output().join(name);
    let bytes = archive(&files).map_err(|e| messages::file(&path, e))?;
    if bytes.len() > MAX_PACKAGE_BYTES {
        return Err(messages::package_too_large(bytes.len(), MAX_PACKAGE_BYTES));
    }
    project.write(&path, &bytes)?;
    Ok(path)
}
