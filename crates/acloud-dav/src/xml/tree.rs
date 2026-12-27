use quick_xml::events::Event;
use quick_xml::name::ResolveResult;
use quick_xml::reader::NsReader;

use crate::refusal::Refusal;

const MAX_DEPTH: usize = 48;

#[derive(Debug, Default)]
pub struct Element {
    pub ns: String,
    pub name: String,
    pub text: String,
    pub children: Vec<Element>,
    pub attrs: Vec<(String, String)>,
}

impl Element {
    pub fn is(&self, ns: &str, name: &str) -> bool {
        self.ns == ns && self.name == name
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    pub fn child(&self, ns: &str, name: &str) -> Option<&Element> {
        self.children.iter().find(|child| child.is(ns, name))
    }
}

fn malformed() -> Refusal {
    Refusal::bad_request("The request body is not well-formed XML")
}

fn open_element(
    resolved: &ResolveResult<'_>,
    start: &quick_xml::events::BytesStart<'_>,
) -> Result<Element, Refusal> {
    let ns = match resolved {
        ResolveResult::Bound(namespace) => plain(namespace.0)?,
        ResolveResult::Unbound => String::new(),
        ResolveResult::Unknown(_) => return Err(malformed()),
    };
    let attrs = start
        .attributes()
        .with_checks(false)
        .filter_map(std::result::Result::ok)
        .filter(|attribute| {
            let key = attribute.key.as_ref();
            key != "xmlns" && !key.starts_with("xmlns:")
        })
        .map(|attribute| {
            let name = attribute.key.local_name().as_ref().to_owned();
            Ok((name, plain(&attribute.value)?))
        })
        .collect::<Result<_, Refusal>>()?;
    Ok(Element {
        ns,
        name: start.local_name().as_ref().to_owned(),
        attrs,
        ..Element::default()
    })
}

fn reference_char(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let digits = name.strip_prefix('#')?;
            let code = match digits.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => digits.parse().ok()?,
            };
            char::from_u32(code)
        }
    }
}

fn plain(raw: &str) -> Result<String, Refusal> {
    let mut parts = raw.split('&');
    let mut text = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let (name, rest) = part.split_once(';').ok_or_else(malformed)?;
        text.push(reference_char(name).ok_or_else(malformed)?);
        text.push_str(rest);
    }
    Ok(text)
}

struct Builder {
    stack: Vec<Element>,
    root: Option<Element>,
}

impl Builder {
    fn finish_element(&mut self, element: Element) {
        match self.stack.last_mut() {
            Some(parent) => parent.children.push(element),
            None => self.root = Some(element),
        }
    }

    fn push_text(&mut self, text: &str) {
        if let Some(top) = self.stack.last_mut() {
            top.text.push_str(text);
        }
    }
}

pub fn parse(body: &str) -> Result<Option<Element>, Refusal> {
    let mut reader = NsReader::from_str(body);
    let mut builder = Builder {
        stack: Vec::new(),
        root: None,
    };
    loop {
        let (resolved, event) = reader.read_resolved_event().map_err(|_| malformed())?;
        match event {
            Event::Start(start) => {
                let element = open_element(&resolved, &start)?;
                if builder.stack.len() >= MAX_DEPTH {
                    return Err(Refusal::bad_request(
                        "The XML document is nested too deeply",
                    ));
                }
                builder.stack.push(element);
            }
            Event::Empty(start) => {
                let element = open_element(&resolved, &start)?;
                builder.finish_element(element);
            }
            Event::End(_) => {
                let element = builder.stack.pop().ok_or_else(malformed)?;
                builder.finish_element(element);
            }
            Event::Text(text) => builder.push_text(&text.xml10_content()),
            Event::CData(data) => builder.push_text(&data.into_inner()),
            Event::GeneralRef(reference) => {
                let character = reference_char(&reference.into_inner()).ok_or_else(malformed)?;
                builder.push_text(character.encode_utf8(&mut [0; 4]));
            }
            Event::DocType(_) => {
                return Err(Refusal::bad_request("DTDs are not allowed"));
            }
            Event::Eof => break,
            Event::Comment(_) | Event::Decl(_) | Event::PI(_) => {}
        }
    }
    if builder.stack.is_empty() {
        Ok(builder.root)
    } else {
        Err(malformed())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_namespaces_regardless_of_prefix() {
        let xml = r#"<a:propfind xmlns:a="DAV:" xmlns:z="http://owncloud.org/ns"><a:prop><z:fileid/><a:getetag/></a:prop></a:propfind>"#;
        let root = parse(xml).unwrap().unwrap();
        assert!(root.is("DAV:", "propfind"));
        let prop = root.child("DAV:", "prop").unwrap();
        assert!(prop.children[0].is("http://owncloud.org/ns", "fileid"));
        assert!(prop.children[1].is("DAV:", "getetag"));
    }

    #[test]
    fn collects_text_and_references() {
        let root = parse(r#"<a xmlns="x">1 &amp; 2 &#65;<![CDATA[<z>]]></a>"#)
            .unwrap()
            .unwrap();
        assert_eq!(root.text, "1 & 2 A<z>");
    }

    #[test]
    fn attributes_are_kept_without_namespace_declarations() {
        let root = parse(
            r#"<c:time-range xmlns:c="urn:c" start="20260101T000000Z" end="20260201T000000Z"/>"#,
        )
        .unwrap()
        .unwrap();
        assert_eq!(root.attr("start"), Some("20260101T000000Z"));
        assert_eq!(root.attr("end"), Some("20260201T000000Z"));
        assert_eq!(root.attr("c"), None);
        assert_eq!(root.attrs.len(), 2);
    }

    #[test]
    fn attributes_and_namespaces_are_read_without_their_escapes() {
        let root = parse(r#"<a xmlns="x?1&amp;2" b="&lt;&#65;"/>"#)
            .unwrap()
            .unwrap();
        assert_eq!((root.ns.as_str(), root.attr("b")), ("x?1&2", Some("<A")));
        assert!(parse(r#"<a b="&nope;"/>"#).is_err());
    }

    #[test]
    fn empty_body_is_none() {
        assert!(parse("  ").unwrap().is_none());
    }

    #[test]
    fn rejects_dtd_and_unknown_entities() {
        assert!(parse("<!DOCTYPE a [<!ENTITY x \"y\">]><a>&x;</a>").is_err());
        assert!(parse("<a>&x;</a>").is_err());
    }

    #[test]
    fn rejects_unbalanced_and_unknown_prefix() {
        assert!(parse("<a><b></a>").is_err());
        assert!(parse("<a>").is_err());
        assert!(parse("<q:a/>").is_err());
    }

    #[test]
    fn caps_nesting_depth() {
        let deep = "<a>".repeat(200) + &"</a>".repeat(200);
        assert!(parse(&deep).is_err());
    }
}
