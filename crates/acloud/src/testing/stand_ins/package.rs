//! The files the plugin brings, read from the folder `plugin.toml` names. The
//! cloud keeps them with the installed version.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use super::{StandIns, limits};
use crate::host::{Answer, Fault, FaultKind};
use crate::package::File;

fn missing() -> Fault {
    let message =
        "no such file: paths start inside the folder that package_files in plugin.toml names";
    Fault::new(FaultKind::NotFound, message)
}

fn unreadable(error: std::io::Error) -> Fault {
    Fault::new(FaultKind::Unavailable, error.to_string())
}

fn is_plain(path: &str) -> bool {
    let is_segment = |segment: &str| {
        let mut bytes = segment.bytes();
        !segment.is_empty()
            && !segment.starts_with('.')
            && bytes.all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    };
    path.split('/').all(is_segment)
}

fn walk(folder: &Path, start: &str, found: &mut Vec<String>) -> std::io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = format!("{start}{name}");
        if entry.path().is_dir() {
            walk(&entry.path(), &format!("{path}/"), found)?;
        } else if !name.starts_with('.') {
            found.push(path);
        }
    }
    Ok(())
}

/// The content is another one once somebody wrote to the file.
fn edition(of: &fs::Metadata) -> String {
    let written = of.modified().ok();
    let written = written.and_then(|at| at.duration_since(UNIX_EPOCH).ok());
    let nanos = written.map_or(0, |since| since.as_nanos());
    format!("{nanos:x}-{:x}", of.len())
}

fn about(folder: &Path, path: &str) -> Answer<File> {
    let about = fs::metadata(folder.join(path)).map_err(unreadable)?;
    Ok(File {
        path: path.to_owned(),
        size: about.len(),
        edition: edition(&about),
    })
}

impl StandIns {
    fn brought(&self) -> Option<PathBuf> {
        self.declared.as_ref()?.brought()
    }

    /// Every path of the folder, sorted: a file is only found by one of them.
    fn paths(&self) -> Answer<Vec<String>> {
        let mut found = Vec::new();
        if let Some(folder) = self.brought() {
            walk(&folder, "", &mut found).map_err(unreadable)?;
        }
        found.retain(|path| is_plain(path));
        found.sort();
        Ok(found)
    }

    pub(super) fn package_file(&self, path: &str) -> Answer<File> {
        let is_known = self.paths()?.iter().any(|known| known == path);
        let folder = self.brought().filter(|_| is_known).ok_or_else(missing)?;
        about(&folder, path)
    }

    pub(super) fn package_page(&self, after: Option<&str>, limit: u32) -> Answer<Vec<File>> {
        limits::page_of_files(limit)?;
        let Some(folder) = self.brought() else {
            return Ok(Vec::new());
        };
        let paths = self.paths()?.into_iter();
        let rest = paths.filter(|path| after.is_none_or(|after| path.as_str() > after));
        let page = rest.take(limit as usize);
        page.map(|path| about(&folder, &path)).collect()
    }

    pub(super) fn package_bytes(
        &self,
        (path, edition): (&str, &str),
        offset: u64,
        length: u32,
    ) -> Answer<Vec<u8>> {
        let found = self.package_file(path)?;
        if found.edition != edition {
            let message = "another version of the app runs now, open the file again";
            return Err(Fault::new(FaultKind::Conflict, message));
        }
        let folder = self.brought().ok_or_else(missing)?;
        let bytes = fs::read(folder.join(path)).map_err(unreadable)?;
        let start = bytes.len().min(offset as usize);
        let end = bytes.len().min(start + length.min(limits::READ) as usize);
        Ok(bytes[start..end].to_vec())
    }
}
