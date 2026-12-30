use std::fmt::Display;

use crate::Failure;

pub fn unreadable(problem: impl Display) -> Failure {
    Failure::with_fix(
        format!("plugin.toml cannot be read: {problem}"),
        "It holds [fetch] hosts, [device] keeps, [settings.<name>], [secrets], [notifications.<kind>], [[opens]], [[creates]] and [[begins]].",
    )
}

pub fn bad_host(host: &str) -> Failure {
    Failure::new(format!(
        "`{host}` under [fetch] hosts is not a host name like api.example.org"
    ))
}

pub fn bad_folder(name: &str) -> Failure {
    Failure::new(format!(
        "package_files = \"{name}\" has to name one folder beside plugin.toml, in small letters, such as \"data\". \
         The folders a plugin already has are taken: assets, deps, licences, migrations, page, src, surface, target, tests, tools"
    ))
}

pub fn no_files_brought(folder: &str) -> Failure {
    Failure::new(format!(
        "package_files names {folder}, but there are no files in {folder}/: add them or remove the line"
    ))
}

pub fn bad_file_name(file: &str) -> Failure {
    Failure::new(format!(
        "{file} cannot be packed: use letters, digits, `.`, `_` and `-`, at most 200 characters, and no `.` in front"
    ))
}

pub fn too_many_brought(count: usize, limit: usize) -> Failure {
    Failure::new(format!(
        "the plugin brings {count} files, the most is {limit}: join small files into one"
    ))
}

pub fn bad_entry(what: &str, name: &str) -> Failure {
    Failure::new(format!(
        "the {what} `{name}` in plugin.toml needs a name in small letters and a text"
    ))
}

pub fn bad_connects(name: &str) -> Failure {
    Failure::with_fix(
        format!("[connects.{name}] in plugin.toml does not say clearly where it leads"),
        "Write ports = [443] and hosts = \"any\" or hosts = [\"*.example.org\"].",
    )
}

pub fn too_many_connects(most: usize) -> Failure {
    Failure::new(format!(
        "plugin.toml names more than {most} [connects.<name>]: put ports and hosts together"
    ))
}

pub fn setting(name: &str, fault: &str) -> Failure {
    Failure::new(format!("[settings.{name}] in plugin.toml {fault}"))
}

pub fn no_english(kind: &str) -> Failure {
    Failure::new(format!(
        "[notifications.{kind}] needs an English text: add en = \"...\""
    ))
}

pub fn gaps_differ(kind: &str, language: &str) -> Failure {
    Failure::new(format!(
        "[notifications.{kind}] has other gaps like {{title}} in `{language}` than in `en`"
    ))
}

pub fn not_named(call: &str, section: &str) -> Failure {
    Failure::new(format!(
        "the plugin {call}, but plugin.toml names nothing under {section}: add it there"
    ))
}

pub fn not_used(section: &str, call: &str) -> Failure {
    Failure::new(format!(
        "plugin.toml has {section}, but the plugin never {call}: remove it"
    ))
}

pub fn not_signing(name: &str) -> Failure {
    Failure::new(format!(
        "Declare [signing.{name}] in plugin.toml to get the token itself."
    ))
}

pub fn not_own(name: &str) -> Failure {
    Failure::new(format!(
        "Declare [signing.{name}] with kind = \"rsa-sha256\" in plugin.toml to sign with a key of your own."
    ))
}

pub fn made_here(name: &str) -> Failure {
    Failure::new(format!(
        "[signing.{name}] is a key a.cloud makes: use it with sign and public_key."
    ))
}
