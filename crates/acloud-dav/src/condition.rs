/// What a program demands of the thing it writes over, from `If-Match`,
/// `If-None-Match` and `If`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum When {
    Always,
    /// Only where nothing is yet.
    Absent,
    /// Only where something is.
    Present,
    /// Only what still has this etag.
    Unchanged(String),
}

pub(crate) fn unquote(tag: &str) -> &str {
    let tag = tag.trim();
    let tag = tag.strip_prefix("W/").unwrap_or(tag);
    tag.strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
        .unwrap_or(tag)
}

fn tag_in_if(value: &str) -> Option<&str> {
    let (_, rest) = value.split_once('[')?;
    let (tag, others) = rest.split_once(']')?;
    (!value.contains("Not ") && !others.contains('[')).then_some(tag)
}

impl When {
    pub(crate) fn of<'a>(header: impl Fn(&str) -> Option<&'a str>) -> Self {
        if header("if-none-match").is_some_and(|value| value.trim() == "*") {
            return Self::Absent;
        }
        match header("if-match").or_else(|| header("if").and_then(tag_in_if)) {
            Some(value) if value.trim() == "*" => Self::Present,
            Some(value) => Self::Unchanged(unquote(value).to_owned()),
            None => Self::Always,
        }
    }
}
