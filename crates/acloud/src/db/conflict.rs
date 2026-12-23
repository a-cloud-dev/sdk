//! Every key of a table begins with the column that keeps the rows of two
//! places apart. An author never sees it, so the list after `ON CONFLICT` gets
//! it here.

use std::borrow::Cow;

const HIDDEN: &str = "\"tenant\"";

#[derive(Clone, Copy, PartialEq)]
enum Seen {
    Nothing,
    On,
    OnConflict,
}

impl Seen {
    fn next(self, word: &str) -> Self {
        if word.eq_ignore_ascii_case("on") {
            Self::On
        } else if self == Self::On && word.eq_ignore_ascii_case("conflict") {
            Self::OnConflict
        } else {
            Self::Nothing
        }
    }
}

/// The statement with the hidden column in every conflict target.
pub(super) fn targets(text: &str) -> Cow<'_, str> {
    let mut places = Vec::new();
    let mut seen = Seen::Nothing;
    let mut rest = text.char_indices().peekable();
    while let Some((at, letter)) = rest.next() {
        match letter {
            '\'' | '"' => {
                rest.find(|(_, next)| *next == letter);
                seen = Seen::Nothing;
            }
            '-' if text[at..].starts_with("--") => {
                rest.find(|(_, next)| *next == '\n');
            }
            '(' => {
                if seen == Seen::OnConflict && !names_it(&text[at + 1..]) {
                    places.push(at + 1);
                }
                seen = Seen::Nothing;
            }
            letter if letter.is_alphanumeric() || letter == '_' => {
                let mut end = at + letter.len_utf8();
                while let Some((next, letter)) =
                    rest.next_if(|(_, l)| l.is_alphanumeric() || *l == '_')
                {
                    end = next + letter.len_utf8();
                }
                seen = seen.next(&text[at..end]);
            }
            letter if letter.is_whitespace() => {}
            _ => seen = Seen::Nothing,
        }
    }
    if places.is_empty() {
        return Cow::Borrowed(text);
    }
    let mut out = text.to_owned();
    for at in places.into_iter().rev() {
        out.insert_str(at, &format!("{HIDDEN}, "));
    }
    Cow::Owned(out)
}

fn names_it(list: &str) -> bool {
    let list = list.split(')').next().unwrap_or_default();
    list.split(',')
        .any(|name| name.trim().trim_matches('"').eq_ignore_ascii_case("tenant"))
}

#[cfg(test)]
mod tests {
    use super::targets;

    #[test]
    fn only_a_conflict_target_is_completed() {
        let cases = [
            (
                r#"INSERT INTO a (b) VALUES ($1) ON CONFLICT (b, c) DO NOTHING"#,
                r#"INSERT INTO a (b) VALUES ($1) ON CONFLICT ("tenant", b, c) DO NOTHING"#,
            ),
            (
                "insert into a values ($1) on\n conflict(\"b\") do update set c = 1",
                "insert into a values ($1) on\n conflict(\"tenant\", \"b\") do update set c = 1",
            ),
        ];
        let untouched = [
            r#"INSERT INTO a (b) VALUES ('on conflict (b)') ON CONFLICT DO NOTHING"#,
            r#"SELECT "on conflict" (1) -- on conflict (b)"#,
            r#"INSERT INTO a VALUES (1) ON CONFLICT ("tenant", "b") DO NOTHING"#,
            r#"SELECT conflict (1) FROM a JOIN b ON (a.id = b.id)"#,
        ];

        for (written, run) in cases {
            assert_eq!(targets(written), run);
        }
        for text in untouched {
            assert_eq!(targets(text), text);
        }
    }
}
