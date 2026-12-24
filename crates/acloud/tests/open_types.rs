//! What the cloud hands out may grow. A public enum, or a public struct whose
//! fields are all public, says so, or is named here because plugins build it or
//! because it cannot grow.

use std::path::Path;

const CLOSED_OR_BUILT_BY_PLUGINS: &[&str] = &[
    "chat/types.rs Mark",
    "chat/types.rs Message",
    "chat/types.rs NewRoom",
    "chat/types.rs Settings",
    "collections/types.rs Details",
    "collections/types.rs Filter",
    "events/declared.rs Elsewhere",
    "fetch.rs Body",
    "fetch.rs HeaderValue",
    "files.rs Grants",
    "files.rs Keep",
    "files.rs Node",
    "host/mod.rs Level",
    "http/mod.rs Method",
    "http/mod.rs Page",
    "http/mod.rs Response",
    "mail/delivery.rs Rule",
    "mail/delivery.rs Vacation",
    "mail/send.rs Attachment",
    "mail/send.rs Draft",
    "mail/send.rs Sending",
    "mail/types.rs Address",
    "mail/types.rs Marks",
    "mail/types.rs Query",
    "mail/types.rs Selection",
    "meta.rs Route",
    "peer.rs Failure",
    "pages.rs Answer",
    "pages.rs FileSource",
    "pages.rs Presentation",
    "pages.rs Screen",
    "pages.rs ShownFile",
    "pages.rs Watch",
    "render.rs Format",
    "search.rs Batch",
    "search.rs Entry",
    "service/dns.rs Mx",
    "service/dns.rs Tlsa",
    "service/outward.rs Trust",
    "shell.rs AgendaEntry",
    "subject.rs Subject",
    "testing/stand_ins/outward.rs Certificate",
];

const MARK: &str = "non_exhaustive";

fn public_type(line: &str) -> Option<(&str, &str)> {
    let (kind, rest) = line
        .strip_prefix("pub enum ")
        .map(|rest| ("enum", rest))
        .or_else(|| {
            line.strip_prefix("pub struct ")
                .map(|rest| ("struct", rest))
        })?;
    let end = rest.find(|c: char| !c.is_alphanumeric() && c != '_')?;
    Some((kind, &rest[..end]))
}

fn only_public_fields(lines: &[&str]) -> bool {
    let mut fields = lines
        .iter()
        .take_while(|line| **line != "}")
        .map(|line| line.trim())
        .filter(|line| !line.is_empty() && !line.starts_with("//") && !line.starts_with('#'))
        .peekable();
    fields.peek().is_some() && fields.all(|line| line.starts_with("pub "))
}

fn unmarked(root: &Path, folder: &Path, found: &mut Vec<String>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            unmarked(root, &path, found)?;
            continue;
        }
        let text = std::fs::read_to_string(&path)?;
        let lines: Vec<&str> = text.lines().collect();
        for (at, line) in lines.iter().enumerate() {
            let Some((kind, name)) = public_type(line) else {
                continue;
            };
            let marked = lines[..at]
                .iter()
                .rev()
                .take_while(|line| !line.is_empty() && !line.ends_with('}'))
                .any(|line| line.contains(MARK));
            let may_grow =
                kind == "enum" || (line.ends_with('{') && only_public_fields(&lines[at + 1..]));
            if may_grow && !marked {
                let file = path.strip_prefix(root).unwrap_or(&path).display();
                found.push(format!("{file} {name}"));
            }
        }
    }
    Ok(())
}

#[test]
fn what_may_grow_is_marked_or_named() -> std::io::Result<()> {
    let mut found = Vec::new();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    unmarked(&source, &source, &mut found)?;
    found.sort_unstable();
    let mut allowed = CLOSED_OR_BUILT_BY_PLUGINS.to_vec();
    allowed.sort_unstable();
    assert_eq!(
        found, allowed,
        "mark what only the cloud hands out with non_exhaustive, or name it here"
    );
    Ok(())
}
