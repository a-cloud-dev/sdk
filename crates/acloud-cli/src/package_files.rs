//! The files a plugin brings to read them itself, from the folder that
//! `package_files` in `plugin.toml` names.

use crate::messages::declared as messages;
use crate::project::Project;
use crate::surfaces::{self, Asset};
use crate::{Result, declared};

/// What the package or the project already uses for something else.
const TAKEN: [&str; 10] = [
    "assets",
    "deps",
    "licences",
    "migrations",
    "page",
    "src",
    "surface",
    "target",
    "tests",
    "tools",
];
const MAX_NAME: usize = 40;
const MAX_PATH: usize = 200;
const MAX_FILES: usize = 1_500;

pub fn is_folder(name: &str) -> bool {
    let is_plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-';
    (1..=MAX_NAME).contains(&name.len()) && name.bytes().all(is_plain) && !TAKEN.contains(&name)
}

fn is_path(path: &str) -> bool {
    let is_plain = |b: u8| b.is_ascii_alphanumeric() || b"._-".contains(&b);
    path.len() <= MAX_PATH
        && path
            .split('/')
            .all(|part| !part.is_empty() && !part.starts_with('.') && part.bytes().all(is_plain))
}

/// The files of the named folder, sorted, under their paths in the package.
pub fn brought(project: &Project) -> Result<Vec<Asset>> {
    let Some(folder) = declared::load(project)?.package_files else {
        return Ok(Vec::new());
    };
    let place = project.root.join(&folder);
    let mut found = Vec::new();
    if place.is_dir() {
        surfaces::walk(&place, &folder, &mut found)?;
    }
    if found.is_empty() {
        return Err(messages::no_files_brought(&folder));
    }
    let start = folder.len() + 1;
    if let Some(bad) = found.iter().find(|one| !is_path(&one.path[start..])) {
        return Err(messages::bad_file_name(&bad.path));
    }
    if found.len() > MAX_FILES {
        return Err(messages::too_many_brought(found.len(), MAX_FILES));
    }
    found.sort_by(|one, other| one.path.cmp(&other.path));
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::{is_folder, is_path};

    #[test]
    fn folders_and_files_have_plain_names() {
        assert!(is_folder("data") && is_folder("word-lists_2"));
        for name in [
            "",
            ".",
            "..",
            "a/b",
            "Data",
            "assets",
            "src",
            "manifest.toml",
        ] {
            assert!(!is_folder(name), "{name}");
        }
        assert!(is_path("words/en.txt") && is_path("Model.v2.bin"));
        for path in ["", "../a", "a//b", ".hidden", "a b", "\u{e4}.txt"] {
            assert!(!is_path(path), "{path}");
        }
    }
}
