/// What a program demands of the thing it writes over, from `If-Match`,
/// `If-None-Match` and `If`. Ask [`When::holds`] while nobody else can change
/// the thing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum When {
    Always,
    /// Only where nothing is yet.
    Absent,
    /// Only where something is.
    Present,
    /// Only what still has one of these etags. A demand that cannot be read
    /// names none, so that nothing is changed.
    OneOf(Vec<String>),
}

pub(crate) fn unquote(tag: &str) -> &str {
    let tag = tag.trim();
    let tag = tag.strip_prefix("W/").unwrap_or(tag);
    tag.strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
        .unwrap_or(tag)
}

/// The first etag of a list and what follows it.
fn first_tag(list: &str) -> Option<(&str, &str)> {
    let list = list.strip_prefix("W/").unwrap_or(list);
    if let Some(quoted) = list.strip_prefix('"') {
        let (tag, rest) = quoted.split_once('"')?;
        let rest = rest.trim_start();
        return (rest.is_empty() || rest.starts_with(',')).then_some((tag, rest));
    }
    let (tag, rest) = list.split_at(list.find(',').unwrap_or(list.len()));
    let tag = tag.trim_end();
    let is_plain = tag != "*" && !tag.contains(|c: char| c == '"' || c.is_whitespace());
    is_plain.then_some((tag, rest))
}

fn listed(value: &str) -> Option<Vec<String>> {
    let mut tags = Vec::new();
    let mut rest = value;
    loop {
        rest = rest.trim_start_matches(|c: char| c == ',' || c.is_whitespace());
        if rest.is_empty() {
            return Some(tags);
        }
        let (tag, others) = first_tag(rest)?;
        tags.push(tag.to_owned());
        rest = others;
    }
}

fn listed_in_if(value: &str) -> Option<Vec<String>> {
    if value.contains("Not ") {
        return None;
    }
    let conditions = value.split('[').skip(1);
    conditions
        .map(|rest| Some(unquote(rest.split_once(']')?.0).to_owned()))
        .collect()
}

impl When {
    /// Whether the thing may be written, `current` being its etag if it is
    /// there.
    pub fn holds(&self, current: Option<&str>) -> bool {
        match self {
            Self::Always => true,
            Self::Absent => current.is_none(),
            Self::Present => current.is_some(),
            Self::OneOf(tags) => {
                current.is_some_and(|current| tags.iter().any(|tag| tag == unquote(current)))
            }
        }
    }

    pub(crate) fn of<'a>(header: impl Fn(&str) -> Option<&'a str>) -> Self {
        if header("if-none-match").is_some_and(|value| value.trim() == "*") {
            return Self::Absent;
        }
        if let Some(value) = header("if-match") {
            if value.trim() == "*" {
                return Self::Present;
            }
            return Self::OneOf(listed(value).unwrap_or_default());
        }
        match header("if") {
            Some(value) => Self::OneOf(listed_in_if(value).unwrap_or_default()),
            None => Self::Always,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::When;

    fn asked(name: &'static str, value: &'static str) -> When {
        When::of(move |wanted| (wanted == name).then_some(value))
    }

    #[test]
    fn a_list_holds_for_one_of_its_tags_and_nothing_else() {
        for header in [r#""a", W/"b,c""#, r#" "a" ,"b,c" "#] {
            let when = asked("if-match", header);
            assert!(when.holds(Some("a")) && when.holds(Some("b,c")), "{header}");
            assert!(!when.holds(Some("b")) && !when.holds(None), "{header}");
        }
        assert!(asked("if", r#"(["a"]) (["b"])"#).holds(Some("b")));
    }

    #[test]
    fn what_cannot_be_read_holds_for_nothing() {
        let headers = [
            ("if-match", ""),
            ("if-match", ","),
            ("if-match", r#""a"#),
            ("if-match", r#""a" "b""#),
            ("if-match", r#"*, "a""#),
            ("if", "(<opaquelocktoken:1>)"),
            ("if", r#"(Not ["a"])"#),
            ("if", r#"(["a"#),
        ];
        for (name, value) in headers {
            let when = asked(name, value);
            assert!(
                !when.holds(Some("a")) && !when.holds(None),
                "{name}: {value}"
            );
        }
    }
}
