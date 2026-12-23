//! What a.cloud does not offer yet. The SDK already describes it, so a plugin
//! that reaches for it is told here instead of when it is installed.

use crate::{Result, messages};

/// Set while working on the SDK or a.cloud themselves.
const ALLOWED: &str = "ACLOUD_DRAFTS";

const NOT_YET: [(&str, &str); 1] = [("acloud:platform/render@", "making PDF and DOCX")];

fn refused(imports: &[String]) -> Option<&'static str> {
    NOT_YET
        .iter()
        .find(|(interface, _)| imports.iter().any(|name| name.starts_with(interface)))
        .map(|(_, what)| *what)
}

pub(crate) fn require(imports: &[String]) -> Result<()> {
    if std::env::var_os(ALLOWED).is_some() {
        return Ok(());
    }
    match refused(imports) {
        Some(what) => Err(messages::not_offered_yet(what)),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::refused;

    #[test]
    fn a_missing_part_is_named_by_what_it_does() {
        let imports = vec!["acloud:platform/render@1.0.0".to_owned()];
        let offered = vec!["acloud:platform/secrets@1.0.0".to_owned()];

        assert_eq!(refused(&imports), Some("making PDF and DOCX"));
        assert_eq!(refused(&offered), None);
    }
}
