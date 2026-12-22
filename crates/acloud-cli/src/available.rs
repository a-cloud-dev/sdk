//! What a.cloud does not offer yet. The SDK already describes it, so a plugin
//! that reaches for it is told here instead of when it is installed.

use crate::project::Project;
use crate::{Result, declared, messages};

/// Set while working on the SDK or a.cloud themselves.
const ALLOWED: &str = "ACLOUD_DRAFTS";

const NOT_YET: [(&str, &str); 4] = [
    (
        "acloud:platform/files@",
        "reading and writing files of Files",
    ),
    ("acloud:platform/http-client@", "asking other servers"),
    ("acloud:platform/secrets@", "keys of other servers"),
    ("acloud:platform/render@", "making PDF and DOCX"),
];

fn refused<'a>(imports: &[String], named: &[&'a str]) -> Option<&'a str> {
    let used = NOT_YET
        .iter()
        .find(|(interface, _)| imports.iter().any(|name| name.starts_with(interface)))
        .map(|(_, what)| *what);
    used.or_else(|| named.first().copied())
}

pub(crate) fn require(project: &Project, imports: &[String]) -> Result<()> {
    if std::env::var_os(ALLOWED).is_some() {
        return Ok(());
    }
    let declared = declared::load(project)?;
    let sections = [
        ("[fetch] in plugin.toml", !declared.fetch.hosts.is_empty()),
        ("[secrets] in plugin.toml", !declared.secrets.is_empty()),
    ];
    let named: Vec<&str> = sections
        .into_iter()
        .filter_map(|(section, used)| used.then_some(section))
        .collect();
    match refused(imports, &named) {
        Some(what) => Err(messages::not_offered_yet(what)),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::refused;

    #[test]
    fn a_missing_part_is_named_by_what_it_does() {
        let imports = vec!["acloud:platform/secrets@1.0.0".to_owned()];
        let offered = vec!["acloud:platform/blobs@1.0.0".to_owned()];

        assert_eq!(refused(&imports, &[]), Some("keys of other servers"));
        assert_eq!(refused(&offered, &[]), None);
        assert_eq!(refused(&offered, &["[fetch]"]), Some("[fetch]"));
    }
}
