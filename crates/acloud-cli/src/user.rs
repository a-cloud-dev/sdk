use std::fs::{DirBuilder, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::messages::finish as messages;
use crate::{Result, listing, messages as general};

fn set(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn chosen() -> Option<PathBuf> {
    set("ACLOUD_CONFIG_DIR")
        .or_else(|| set("XDG_CONFIG_HOME").map(|base| base.join("acloud")))
        .or_else(|| set("APPDATA").map(|base| base.join("acloud")))
        .or_else(|| set("HOME").map(|base| base.join(".config").join("acloud")))
}

fn is_plugin(folder: &Path) -> bool {
    folder.join("Cargo.toml").is_file() && folder.join(listing::FILE).is_file()
}

pub fn folder() -> Result<PathBuf> {
    let folder = chosen().ok_or_else(messages::no_settings_folder)?;
    let full = std::path::absolute(&folder).map_err(|e| general::file(&folder, e))?;
    if full.ancestors().any(is_plugin) {
        return Err(messages::settings_in_plugin(&full));
    }
    Ok(full)
}

pub fn ensure(folder: &Path) -> Result<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder
        .create(folder)
        .map_err(|e| general::file(folder, e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let owner_only = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(folder, owner_only).map_err(|e| general::file(folder, e))?;
    }
    Ok(())
}

fn owner_only() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.write(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
}

pub fn create_private(path: &Path, bytes: &[u8]) -> Result<()> {
    owner_only()
        .create_new(true)
        .open(path)
        .and_then(|mut file| file.write_all(bytes))
        .map_err(|e| general::file(path, e))
}

pub fn open_private(path: &Path) -> Result<File> {
    owner_only()
        .create(true)
        .truncate(false)
        .open(path)
        .map_err(|e| general::file(path, e))
}

pub fn replace_private(path: &Path, bytes: &[u8]) -> Result<()> {
    let temporary = path.with_extension("new");
    owner_only()
        .create(true)
        .truncate(true)
        .open(&temporary)
        .and_then(|mut file| file.write_all(bytes))
        .and_then(|()| std::fs::rename(&temporary, path))
        .map_err(|e| general::file(path, e))
}
