//! The files a plugin opens and makes: `[[opens]]` and `[[creates]]` of
//! `plugin.toml`. The cloud refuses a package that breaks these rules.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::project::Project;
use crate::{Result, messages};

const FILES: &str = "acloud:platform/files@";
const PLACEHOLDER: &str = "{file}";
const MAX_SECTIONS: usize = 8;
const MAX_EXTENSIONS: usize = 32;
const MAX_EXTENSION: usize = 16;
const MAX_TYPE: usize = 100;
const MAX_PATH: usize = 200;
const MAX_NAME: usize = 60;
const MAX_TEMPLATE_BYTES: u64 = 1024 * 1024;
const TEMPLATES: [&str; 8] = ["docx", "xlsx", "pptx", "pdf", "txt", "json", "bin", "dat"];

/// Kinds of files the plugin opens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Opens {
    /// Endings of the file names, without the dot.
    pub extensions: Vec<String>,
    /// Media types, such as `text/plain`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<String>,
    /// The page that opens the file. `{file}` is replaced by its id.
    pub path: String,
    /// Whether the plugin may change the file.
    #[serde(default)]
    pub write: bool,
}

/// A kind of file a person can make with the plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Creates {
    /// The ending of the new file. It has to stand in `[[opens]]` too.
    pub extension: String,
    /// A file in `assets/` the new one starts as, at most 1 MiB.
    pub template: String,
    /// What the menu calls it, one text per language.
    pub names: BTreeMap<String, String>,
}

fn is_extension(text: &str) -> bool {
    (1..=MAX_EXTENSION).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}

fn is_type(text: &str) -> bool {
    text.len() <= MAX_TYPE
        && text.split('/').count() == 2
        && text.split('/').all(|part| !part.is_empty())
        && text.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"/+.-".contains(&byte)
        })
}

fn is_path(path: &str) -> bool {
    let rest = path.replacen(PLACEHOLDER, "0", 1);
    path.len() <= MAX_PATH
        && path.contains(PLACEHOLDER)
        && rest.starts_with('/')
        && !rest.contains("//")
        && !rest.contains("..")
        && rest
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"/_-.?=&".contains(&byte))
}

fn is_opener(section: &Opens) -> bool {
    (1..=MAX_EXTENSIONS).contains(&section.extensions.len())
        && section.extensions.iter().all(|one| is_extension(one))
        && section.types.len() <= MAX_EXTENSIONS
        && section.types.iter().all(|one| is_type(one))
        && is_path(&section.path)
}

fn is_template_name(name: &str) -> bool {
    let is_segment = |segment: &str| {
        !segment.is_empty()
            && !segment.starts_with('.')
            && segment
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
    };
    name.len() <= MAX_PATH
        && name.split('/').all(is_segment)
        && name
            .rsplit_once('.')
            .is_some_and(|(_, extension)| TEMPLATES.contains(&extension))
}

/// Where a template lies in the project and in the package.
pub fn template_file(template: &str) -> String {
    format!("assets/{template}")
}

fn is_template(project: &Project, template: &str) -> bool {
    let found = project.root.join(template_file(template)).canonicalize();
    let inside = project.root.canonicalize();
    let (Ok(found), Ok(inside)) = (found, inside) else {
        return false;
    };
    is_template_name(template)
        && found.starts_with(inside)
        && std::fs::metadata(found).is_ok_and(|it| it.is_file() && it.len() <= MAX_TEMPLATE_BYTES)
}

fn is_creator(project: &Project, section: &Creates, opens: &[Opens]) -> bool {
    let is_name = |name: &String| (1..=MAX_NAME).contains(&name.chars().count());
    opens
        .iter()
        .any(|one| one.extensions.contains(&section.extension))
        && section.names.contains_key("en")
        && section.names.values().all(is_name)
        && is_template(project, &section.template)
}

pub fn check(
    project: &Project,
    opens: &[Opens],
    creates: &[Creates],
    imports: &[String],
) -> Result<()> {
    if opens.is_empty() && creates.is_empty() {
        return Ok(());
    }
    let has_page = project.root.join("page").join("index.tsx").is_file();
    if !has_page || !imports.iter().any(|name| name.starts_with(FILES)) {
        return Err(messages::opening_needs_a_page_and_files());
    }
    if opens.len() > MAX_SECTIONS || !opens.iter().all(is_opener) {
        return Err(messages::bad_opens());
    }
    let is_creator = |one: &Creates| is_creator(project, one, opens);
    if creates.len() > MAX_SECTIONS || !creates.iter().all(is_creator) {
        return Err(messages::bad_creates());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_stays_inside_the_app_and_names_the_file() {
        assert!(is_path("/open/{file}"));
        assert!(is_path("/?open={file}"));
        for path in [
            "/open",
            "open/{file}",
            "//other.example/{file}",
            "/../admin/{file}",
            "/a b/{file}",
            "/%2e%2e/{file}",
            "/{file}#x",
            "/{file}/{file}",
        ] {
            assert!(!is_path(path), "{path}");
        }
    }

    #[test]
    fn extensions_types_and_templates_are_plain_names() {
        assert!(is_extension("docx") && is_type("text/plain"));
        assert!(is_template_name("blank.docx") && is_template_name("new/blank.txt"));
        for extension in ["", ".docx", "DOCX", "a/b", "waytoolongextension"] {
            assert!(!is_extension(extension), "{extension}");
        }
        for kind in ["text", "text/", "a/b/c", "Text/Plain", "text/plain; q=1"] {
            assert!(!is_type(kind), "{kind}");
        }
        for template in ["", "blank", "../blank.docx", ".blank.docx", "blank.exe"] {
            assert!(!is_template_name(template), "{template}");
        }
    }
}
