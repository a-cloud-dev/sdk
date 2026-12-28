//! What is handed out does not tell who built it: programs are compiled without the
//! home folder of the author, and no file of a package may name it.

use std::path::{MAIN_SEPARATOR, PathBuf};

use memchr::memmem::Finder;

use crate::Result;
use crate::messages::finish as messages;

const SHOWN_AS: &str = "~";

fn home() -> Option<PathBuf> {
    std::env::home_dir().filter(|home| home.parent().is_some())
}

/// What the compiler needs to write `~` in place of the home folder.
pub(crate) fn compiler_flag() -> Option<String> {
    let home = home()?;
    Some(format!("--remap-path-prefix={}={SHOWN_AS}", home.to_str()?))
}

fn telling<'a>(
    files: impl IntoIterator<Item = (&'a String, &'a Vec<u8>)>,
    home: &str,
) -> Vec<&'a str> {
    let folder = format!("{}{MAIN_SEPARATOR}", home.trim_end_matches(MAIN_SEPARATOR));
    let finder = Finder::new(&folder);
    let told = files
        .into_iter()
        .filter(|(_, bytes)| finder.find(bytes).is_some());
    told.map(|(path, _)| path.as_str()).collect()
}

/// Stops when a file of the package holds the home folder of whoever builds it.
pub(crate) fn require_untold<'a>(
    files: impl IntoIterator<Item = (&'a String, &'a Vec<u8>)>,
) -> Result<()> {
    let Some(home) = home() else {
        return Ok(());
    };
    let found = telling(files, &home.to_string_lossy());
    if found.is_empty() {
        Ok(())
    } else {
        Err(messages::tells_who_built_it(&found))
    }
}

#[cfg(test)]
mod tests {
    use super::telling;

    fn packed(files: &[(&str, &str)]) -> Vec<(String, Vec<u8>)> {
        let files = files.iter();
        files
            .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
            .collect()
    }

    fn listed(files: &[(String, Vec<u8>)]) -> impl Iterator<Item = (&String, &Vec<u8>)> {
        files.iter().map(|(path, bytes)| (path, bytes))
    }

    #[test]
    #[cfg(unix)]
    fn only_files_with_the_whole_folder_are_named() {
        let files = packed(&[
            ("a.wasm", "\0asm\0x/home/ann/.cargo/registry"),
            ("b.wasm", "~/.cargo/registry"),
            ("c.txt", "/home/anna/notes"),
            ("d.txt", "file:///home/ann/x"),
        ]);

        assert_eq!(telling(listed(&files), "/home/ann"), ["a.wasm", "d.txt"]);
        assert_eq!(telling(listed(&files), "/home/ann/"), ["a.wasm", "d.txt"]);
    }
}
