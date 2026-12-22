use roxmltree::{Document, Node};

use crate::{Result, messages};

/// Only shapes drawn in the file itself: no scripts and nothing loaded from outside.
fn is_self_contained(node: Node) -> bool {
    let name = node.tag_name().name();
    if matches!(name, "script" | "foreignObject" | "iframe") {
        return false;
    }
    let attributes_are_safe = node.attributes().all(|attribute| {
        let value = attribute.value().trim();
        let is_handler = attribute.name().starts_with("on");
        let is_outside_link = attribute.name() == "href" && !value.starts_with('#');
        !is_handler && !is_outside_link && !loads(value)
    });
    let text_is_safe = name != "style" || !node.text().is_some_and(loads);
    attributes_are_safe && text_is_safe
}

fn loads(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    value.contains("@import")
        || value
            .split("url(")
            .skip(1)
            .any(|rest| !rest.trim_start_matches(['"', '\'', ' ']).starts_with('#'))
}

fn is_square(root: Node) -> bool {
    let Some(view) = root.attribute("viewBox") else {
        return false;
    };
    let numbers: Vec<f64> = view
        .split([' ', ','])
        .filter_map(|part| part.parse().ok())
        .collect();
    matches!(numbers.as_slice(), [_, _, width, height] if width == height && *width > 0.0)
}

pub(super) fn check_vector(file: &str, bytes: &[u8]) -> Result<()> {
    let text = std::str::from_utf8(bytes).map_err(|_| messages::broken_file(file))?;
    let document = Document::parse(text).map_err(|_| messages::broken_file(file))?;
    let root = document.root_element();
    if root.tag_name().name() != "svg" {
        return Err(messages::broken_file(file));
    }
    if !is_square(root) {
        return Err(messages::icon_not_square(file));
    }
    let all_safe = root
        .descendants()
        .filter(Node::is_element)
        .all(is_self_contained);
    if all_safe {
        Ok(())
    } else {
        Err(messages::picture_not_self_contained(file))
    }
}
