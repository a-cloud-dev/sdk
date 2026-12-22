//! `acloud-plugin new`: a small plugin that builds and has a test.

use std::path::{Path, PathBuf};

use crate::project::valid_name;
use crate::{Result, messages};

const FILES: [(&str, &str); 14] = [
    (
        "Cargo.toml",
        include_str!("../../../templates/plugin/Cargo.toml.in"),
    ),
    (
        "src/lib.rs",
        include_str!("../../../templates/plugin/src/lib.rs"),
    ),
    (
        "tests/plugin.rs",
        include_str!("../../../templates/plugin/tests/plugin.rs"),
    ),
    (
        "migrations/0001_initial.sql",
        include_str!("../../../templates/plugin/migrations/0001_initial.sql"),
    ),
    (
        "migrations/schema.json",
        include_str!("../../../templates/plugin/migrations/schema.json"),
    ),
    (
        "listing.toml",
        include_str!("../../../templates/plugin/listing.toml"),
    ),
    (
        "assets/icon.svg",
        include_str!("../../../templates/plugin/assets/icon.svg"),
    ),
    (
        "package.json",
        include_str!("../../../templates/plugin/package.json.in"),
    ),
    (
        "page/index.tsx",
        include_str!("../../../templates/plugin/page/index.tsx"),
    ),
    (
        "page/page.json",
        include_str!("../../../templates/plugin/page/page.json"),
    ),
    (
        "page/generated.ts",
        include_str!("../../../templates/plugin/page/generated.ts"),
    ),
    (
        "page/page.test.ts",
        include_str!("../../../templates/plugin/page/page.test.ts"),
    ),
    (
        "page/tsconfig.json",
        include_str!("../../../templates/plugin/page/tsconfig.json"),
    ),
    (".gitignore", "/target\n/node_modules\n"),
];

/// What `acloud-plugin new --files` writes instead: documents with an attached file.
const WITH_FILES: [(&str, &str); 9] = [
    (
        "page/page.json",
        include_str!("../../../templates/files/page/page.json"),
    ),
    (
        "listing.toml",
        include_str!("../../../templates/files/listing.toml"),
    ),
    (
        "src/lib.rs",
        include_str!("../../../templates/files/src/lib.rs"),
    ),
    (
        "tests/plugin.rs",
        include_str!("../../../templates/files/tests/plugin.rs"),
    ),
    (
        "page/index.tsx",
        include_str!("../../../templates/files/page/index.tsx"),
    ),
    (
        "page/page.test.ts",
        include_str!("../../../templates/files/page/page.test.ts"),
    ),
    (
        "migrations/0001_initial.sql",
        include_str!("../../../templates/files/migrations/0001_initial.sql"),
    ),
    (
        "migrations/schema.json",
        include_str!("../../../templates/files/migrations/schema.json"),
    ),
    (
        "page/generated.ts",
        include_str!("../../../templates/files/page/generated.ts"),
    ),
];

const COLORS: [&str; 6] = [
    "#1a73e8", "#188038", "#b06000", "#c5221f", "#8430ce", "#007b83",
];

fn title(name: &str) -> String {
    let spaced = name.replace('-', " ");
    let mut letters = spaced.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

fn color(name: &str) -> &'static str {
    let sum: usize = name.bytes().map(usize::from).sum();
    COLORS[sum % COLORS.len()]
}

/// Today as `YYYY-MM-DD`, counted from the days since 1970.
fn today() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |passed| passed.as_secs());
    date(seconds / 86_400)
}

fn date(days: u64) -> String {
    let shifted = days + 719_468;
    let era = shifted / 146_097;
    let day_of_era = shifted % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

fn filled(template: &str, name: &str, sdk: &str, ui: &str) -> String {
    let title = title(name);
    let letter: String = title.chars().take(1).collect();
    template
        .replace("\"{{sdk}}\"", sdk)
        .replace("\"{{ui}}\"", ui)
        .replace("{{name}}", name)
        .replace("{{title}}", &title)
        .replace("{{letter}}", &letter)
        .replace("{{color}}", color(name))
        .replace("{{date}}", &today())
        .replace("plugin_crate", &name.replace('-', "_"))
}

/// The folder of the `acloud` crate new plugins depend on.
pub fn default_sdk() -> PathBuf {
    std::env::var_os("ACLOUD_SDK").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../acloud"),
        PathBuf::from,
    )
}

pub fn create(parent: &Path, name: &str, sdk: &Path, with_files: bool) -> Result<PathBuf> {
    if !valid_name(name) {
        return Err(messages::bad_name(name));
    }
    let root = parent.join(name);
    if root.exists() {
        return Err(messages::already_exists(&root));
    }
    let sdk = sdk.canonicalize().map_err(|e| messages::file(sdk, e))?;
    let ui = sdk.join("../../ui");
    let ui = ui.canonicalize().map_err(|e| messages::file(&ui, e))?;
    let ui = serde_json::Value::from(format!("file:{}", ui.display())).to_string();
    let sdk = toml::Value::from(sdk.display().to_string()).to_string();
    for (file, plain) in FILES {
        let replaced = WITH_FILES
            .iter()
            .find(|(other, _)| with_files && *other == file);
        let template = replaced.map_or(plain, |(_, template)| template);
        let path = root.join(file);
        let text = filled(template, name, &sdk, &ui);
        let parent = path.parent().unwrap_or(&root);
        std::fs::create_dir_all(parent).map_err(|e| messages::file(parent, e))?;
        std::fs::write(&path, text).map_err(|e| messages::file(&path, e))?;
    }
    Ok(root)
}

#[cfg(test)]
mod tests {
    use super::date;

    #[test]
    fn days_since_1970_become_dates() {
        assert_eq!(date(0), "1970-01-01");
        assert_eq!(date(11_016), "2000-02-29");
        assert_eq!(date(20_809), "2026-12-22");
    }
}
