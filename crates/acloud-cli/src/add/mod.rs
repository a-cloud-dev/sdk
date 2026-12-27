//! `acloud-plugin add`: take over the functions of another plugin.

mod line;
mod source;

use std::path::Path;

use acloud_peers::{Client, Offer, client};

use crate::project::{Project, valid_name};
use crate::{Result, events, messages};

/// What was pinned and written.
#[derive(Debug)]
pub struct Added {
    pub version: String,
    pub functions: Vec<String>,
    /// The constants of its events.
    pub events: Vec<String>,
    /// The line now in `src/lib.rs`.
    pub line: String,
    /// One way to use what it gave.
    pub example: String,
}

/// Pins what `name` offers and writes the line that calls it.
pub fn add(project: &Project, name: &str, from: Option<&Path>) -> Result<Added> {
    take(project, name, from, false)
}

/// Like [`add`], for a plugin that may be missing: the calls then answer that it
/// is unavailable.
pub fn add_optional(project: &Project, name: &str, from: Option<&Path>) -> Result<Added> {
    take(project, name, from, true)
}

fn forget(path: &Path) -> Result<()> {
    if path.exists() {
        std::fs::remove_file(path).map_err(|error| messages::file(path, error))?;
    }
    Ok(())
}

fn keep(path: &Path, project: &Project, text: Option<&str>) -> Result<()> {
    match text {
        Some(text) => project.write(path, text.as_bytes()),
        None => forget(path),
    }
}

/// What a plugin of the repository pins to call `name`.
fn pinned_wit(text: &str, name: &str) -> String {
    format!(
        "{}\nworld use-{name} {{\n  import api;\n}}\n",
        text.trim_end()
    )
}

fn example(module: &str, made: &Client) -> String {
    match (made.functions.first(), made.events.first()) {
        (Some(function), _) => format!(
            "{module}::{}({})?;",
            function.name,
            function.arguments.join(", ")
        ),
        (None, Some(event)) => format!("#[acloud::on({module}::{event})]"),
        (None, None) => String::new(),
    }
}

fn take(project: &Project, name: &str, from: Option<&Path>, may_miss: bool) -> Result<Added> {
    if !valid_name(name) {
        return Err(messages::bad_name(name));
    }
    let sibling = project.root.parent().map(|parent| parent.join(name));
    let source = match from {
        Some(path) => path.to_path_buf(),
        None => sibling.unwrap_or_else(|| Path::new(name).to_path_buf()),
    };
    let found = source::read(&source, name)?;
    let wit = found.api.as_deref().map(|text| pinned_wit(text, name));
    let events = found.events.as_ref().map(|(text, _)| text.as_str());
    let made = client(&Offer {
        plugin: name,
        wit: wit.as_deref(),
        events,
        is_optional: may_miss,
    })
    .map_err(messages::unreadable_build)?;
    let module = name.replace('-', "_");
    let line = line::write(project, &module, may_miss && wit.is_some())?;
    let file = project.root.join("deps").join(format!("{name}.wit"));
    keep(&file, project, wit.as_deref())?;
    keep(&events::pinned(&project.root, name), project, events)?;
    Ok(Added {
        example: example(&module, &made),
        version: made.version,
        functions: made.functions.into_iter().map(|f| f.name).collect(),
        events: made.events,
        line,
    })
}
