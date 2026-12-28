//! Packages that lie elsewhere, such as at a release: the folder holds what the
//! store shows and the signatures.

use std::path::Path;

use crate::compat;
use crate::finished::Finished;
use crate::keys;
use crate::messages::finish as messages;
use crate::{Result, index, messages as general, package};

use super::checks::{self, numbers};
use super::folder::Folder;

fn require_next(folder: &Folder, now: &Finished, before: Option<&Finished>) -> Result<()> {
    let version = &now.manifest.version;
    let Some((last, sha256)) = folder.last(&now.manifest.id) else {
        return Ok(());
    };
    if version == last && now.sha256() != sha256 {
        return Err(messages::already_published(version));
    }
    if numbers(version) < numbers(last) {
        return Err(messages::older_than_published(version, last));
    }
    if version == last {
        return Ok(());
    }
    let before = before
        .filter(|one| one.manifest.id == now.manifest.id && one.sha256() == sha256)
        .ok_or_else(|| messages::before_needed(&package::file_name(&now.manifest.id, last)))?;
    checks::tables_fit(&before.files, &now.files)?;
    compat::require(&compat::compare(
        &before.offered()?,
        &now.offered()?,
        version,
    )?)
}

/// Signs a package that is served from the address `at` and lists it in the folder.
pub fn publish_hosted(
    now: &Finished,
    before: Option<&Finished>,
    to: &Path,
    at: &str,
) -> Result<()> {
    let at = super::web_address(at)?;
    let at = at.trim_end_matches('/');
    let name = package::file_name(&now.manifest.id, &now.manifest.version);
    if !at.ends_with(&format!("/{name}")) {
        return Err(messages::other_name(Path::new(at), &name));
    }
    let signer = keys::existing()?.ok_or_else(messages::no_key)?;
    let mut folder = Folder::open(to, &signer)?;
    require_next(&folder, now, before)?;
    let entry = index::entry(&now.bytes, &now.files, &signer, at)?;
    let place = to.join(&now.manifest.id);
    if place.exists() {
        std::fs::remove_dir_all(&place).map_err(|error| general::file(&place, error))?;
    }
    for art in &entry.artwork {
        let file = place.join(&now.manifest.version).join(&art.path);
        let parent = file.parent().unwrap_or(&place);
        std::fs::create_dir_all(parent).map_err(|error| general::file(parent, error))?;
        std::fs::write(&file, &art.bytes).map_err(|error| general::file(&file, error))?;
    }
    folder.put(&now.manifest.id, entry.value);
    folder.save(&signer)
}
