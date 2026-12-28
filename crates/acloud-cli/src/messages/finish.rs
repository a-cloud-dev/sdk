use std::fmt::Display;
use std::path::Path;

use crate::Failure;

pub fn no_settings_folder() -> Failure {
    Failure::with_fix(
        "there is no folder for your settings",
        "Set HOME, or set ACLOUD_CONFIG_DIR to a folder outside your plugins.",
    )
}

pub fn settings_in_plugin(folder: &Path) -> Failure {
    Failure::with_fix(
        format!(
            "{} is inside a plugin; your private key must not be",
            folder.display()
        ),
        "Set ACLOUD_CONFIG_DIR to a folder outside your plugins.",
    )
}

pub fn key_unreadable(path: &Path) -> Failure {
    Failure::with_fix(
        format!("{} does not hold a private key", path.display()),
        "Restore your copy of the file. A new key would not be accepted for published plugins.",
    )
}

pub fn key_open_to_others(path: &Path) -> Failure {
    Failure::with_fix(
        format!("others on this computer can read {}", path.display()),
        format!("Run: chmod 600 {}", path.display()),
    )
}

pub fn no_random(problem: impl Display) -> Failure {
    Failure::new(format!("this computer gave no random numbers: {problem}"))
}

pub fn not_a_package(path: &Path) -> Failure {
    Failure::with_fix(
        format!("{} is not a package", path.display()),
        "Name the .acpkg file that acloud-plugin package wrote.",
    )
}

pub fn lacks(file: &str) -> Failure {
    Failure::new(format!("the package holds no {file}"))
}

pub fn other_name(path: &Path, named: &str) -> Failure {
    Failure::with_fix(
        format!("{} holds {named}", path.display()),
        "The name of a package is its plugin and version. Do not rename it.",
    )
}

pub fn not_understood(name: &str) -> Failure {
    Failure::with_fix(
        format!("this acloud-plugin does not know `{name}` in the package"),
        "Use the acloud-plugin of the SDK that built it, or a newer one.",
    )
}

pub fn no_key() -> Failure {
    Failure::with_fix(
        "signing and publishing need your signing key and there is none",
        "Run: acloud-plugin keys",
    )
}

pub fn tests_do_not_build() -> Failure {
    Failure::with_fix(
        "the tests do not build",
        "Fix them and run: acloud-plugin test",
    )
}

pub fn address_needed() -> Failure {
    Failure::with_fix(
        "the first publication needs the address under which the folder is served",
        "Add it, for example: --url https://plugins.example.com/",
    )
}

pub fn bad_address(address: &str) -> Failure {
    Failure::with_fix(
        format!("`{address}` is not a web address"),
        "Write it like https://plugins.example.com/",
    )
}

pub fn foreign_folder(folder: &Path) -> Failure {
    Failure::with_fix(
        format!(
            "{}: index.json was not written with your key, or was changed by hand",
            folder.display()
        ),
        "Publish with the key that created the folder, or choose another folder.",
    )
}

pub fn already_published(version: &str) -> Failure {
    Failure::with_fix(
        format!("version {version} is already published with other content"),
        "Raise the version in Cargo.toml and add it to listing.toml.",
    )
}

pub fn older_than_published(version: &str, published: &str) -> Failure {
    Failure::with_fix(
        format!("version {version} is older than the published {published}"),
        "Choose a higher version in Cargo.toml.",
    )
}

pub fn migration_changed(name: &str) -> Failure {
    Failure::with_fix(
        format!("{name} was published and is now different or missing"),
        "Restore it. Describe further changes with a new one: acloud-plugin migrate",
    )
}

pub fn migration_behind(name: &str) -> Failure {
    Failure::with_fix(
        format!("{name} is numbered before a published one"),
        "Give it a higher number.",
    )
}

pub fn before_needed(name: &str) -> Failure {
    Failure::with_fix(
        format!("the published {name} is needed for comparing"),
        format!("Fetch it from the address in index.json and add: --before {name}"),
    )
}

pub fn published_file_missing(path: &Path) -> Failure {
    Failure::with_fix(
        format!("{} of the last publication is missing", path.display()),
        "Restore the folder as it was published.",
    )
}

pub fn licences_incomplete(problem: impl Display) -> Failure {
    Failure::with_fix(
        format!("The licences of what your plugin brings along are not complete: {problem}"),
        "Install all packages first. For one without a text, put the text from its repository into licences/ and name it in licences/list.toml, as the guide shows.",
    )
}

const NAMED_AT_MOST: usize = 3;

pub fn files_missing(files: &[String], list: &str) -> Failure {
    let named = files[..files.len().min(NAMED_AT_MOST)].join(", ");
    let more = match files.len().saturating_sub(NAMED_AT_MOST) {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    Failure::new(format!(
        "{named}{more}: named in {list}, but missing. Build or fetch it first"
    ))
}

pub fn tells_who_built_it(files: &[&str]) -> Failure {
    Failure::with_fix(
        format!("your home folder stands in: {}", files.join(", ")),
        "Everyone who gets the package could read it. Build the file again with \
         --remap-path-prefix=\"$HOME=~\" in RUSTFLAGS, or take the path out.",
    )
}
