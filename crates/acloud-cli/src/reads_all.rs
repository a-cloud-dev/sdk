//! `[[reads_all]]` of `plugin.toml`: the kinds of all of a person's files the
//! plugin asks to read. The cloud refuses a package that breaks these rules.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{Result, messages};

const FILES: &str = "acloud:platform/files@";
const MAX_KINDS: usize = 16;
const MAX_WORD: usize = 80;
const WHOLE_FAMILIES: [&str; 3] = ["image", "video", "audio"];
const NOT_KINDS: [&str; 2] = ["application/octet-stream", "httpd/unix-directory"];

/// Kinds of files the plugin asks to read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadsAll {
    /// Media types such as `application/pdf`, or `image/*`, `video/*`,
    /// `audio/*`.
    pub kinds: Vec<String>,
    /// What the plugin does with them, one text per language.
    pub why: BTreeMap<String, String>,
}

fn is_word(text: &str) -> bool {
    (1..=MAX_WORD).contains(&text.len())
        && text.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"+.-".contains(&byte)
        })
}

fn is_kind(kind: &str) -> bool {
    match kind.split_once('/') {
        Some((family, "*")) => WHOLE_FAMILIES.contains(&family),
        Some((family, subtype)) => {
            is_word(family) && is_word(subtype) && !NOT_KINDS.contains(&kind)
        }
        None => false,
    }
}

pub fn check(sections: &[ReadsAll], imports: &[String]) -> Result<()> {
    if sections.is_empty() {
        return Ok(());
    }
    if !imports.iter().any(|name| name.starts_with(FILES)) {
        return Err(messages::reading_needs_files());
    }
    let kinds: Vec<&String> = sections.iter().flat_map(|one| &one.kinds).collect();
    let distinct: BTreeSet<&&String> = kinds.iter().collect();
    let is_sound = kinds.len() <= MAX_KINDS
        && distinct.len() == kinds.len()
        && kinds.iter().all(|kind| is_kind(kind))
        && sections
            .iter()
            .all(|one| !one.kinds.is_empty() && one.why.contains_key("en"));
    if is_sound {
        Ok(())
    } else {
        Err(messages::bad_reads_all())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section(kinds: &[&str]) -> ReadsAll {
        ReadsAll {
            kinds: kinds.iter().map(|kind| (*kind).to_owned()).collect(),
            why: BTreeMap::from([("en".to_owned(), "Sorts them".to_owned())]),
        }
    }

    #[test]
    fn only_named_types_and_three_whole_families_can_be_asked_for() {
        let imports = [format!("{FILES}1.0.0")];
        let fits = |kinds: &[&str]| check(&[section(kinds)], &imports).is_ok();

        assert!(fits(&["application/pdf", "image/*"]));
        for kinds in [
            &["*/*"][..],
            &["text/*"],
            &["application/octet-stream"],
            &["image/*", "image/*"],
            &[],
        ] {
            assert!(!fits(kinds), "{kinds:?}");
        }
        assert!(check(&[section(&["image/*"])], &[]).is_err());
    }
}
