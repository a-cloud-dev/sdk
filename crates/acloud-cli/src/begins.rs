//! What can begin in a plugin with values another app gives: `[[begins]]` of
//! `plugin.toml`. The cloud refuses a package that breaks these rules.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::project::Project;
use crate::{Result, messages};

const FILES: &str = "acloud:platform/files@";
const MAX_SECTIONS: usize = 8;
const MAX_FIELDS: usize = 12;
const MAX_WORD: usize = 32;
const MAX_PATH: usize = 200;
const MAX_NAME: usize = 60;
const WORDS: [&str; 8] = [
    "event", "task", "message", "mail", "issue", "page", "contact", "call",
];
const VOCABULARY: [(&str, Taken); 10] = [
    ("title", Taken::Line),
    ("text", Taken::Text),
    ("people", Taken::People),
    ("from", Taken::Moment),
    ("to", Taken::Moment),
    ("due", Taken::Moment),
    ("place", Taken::Line),
    ("phone", Taken::Line),
    ("about", Taken::Link),
    ("files", Taken::Files),
];
/// The icons of the kit, `ICONS` in `ui/src/marks.ts`.
const KIT_ICONS: &str = include_str!("begins/icons.txt");

/// What stands in one field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Taken {
    /// A line of at most 300 characters.
    Line,
    /// A text of at most 20,000 characters.
    Text,
    /// A day, or a time in a zone.
    Moment,
    /// Ids of people here, or mail addresses.
    People,
    /// A title and an address in the app that gives it.
    Link,
    /// Files of Files, which the plugin may open once the person saves.
    Files,
    /// Copies of files, as if the person had uploaded them.
    Copies,
}

impl Taken {
    const fn is_file(self) -> bool {
        matches!(self, Self::Files | Self::Copies)
    }
}

/// Something that can begin in the plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Begins {
    /// A word like `event`, or one of your own like `cases:case`.
    pub what: String,
    /// The icon beside its name.
    pub icon: String,
    /// The page with the form.
    pub path: String,
    /// It is offered only when all of these fields are given.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<String>,
    /// What the button calls it, one text per language.
    pub names: BTreeMap<String, String>,
    /// The fields the form knows and what stands in them.
    pub takes: BTreeMap<String, Taken>,
}

fn is_word(text: &str) -> bool {
    text.len() <= MAX_WORD
        && text.starts_with(|sign: char| sign.is_ascii_lowercase())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn is_own_word(what: &str) -> bool {
    what.split_once(':')
        .is_some_and(|(app, word)| is_word(app) && is_word(word))
}

fn is_field(name: &str) -> bool {
    name.len() <= MAX_WORD
        && name.starts_with(|sign: char| sign.is_ascii_lowercase())
        && name.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

fn is_path(path: &str) -> bool {
    path.len() <= MAX_PATH
        && path.starts_with('/')
        && !path.contains("//")
        && !path.contains("..")
        && path
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"/_-.?=&".contains(&byte))
}

/// In a word of the kit a field means the same in every app.
fn is_known(name: &str, taken: Taken) -> bool {
    VOCABULARY.iter().any(|(known, kind)| {
        *known == name && (*kind == taken || (kind.is_file() && taken.is_file()))
    })
}

fn is_begin(one: &Begins) -> bool {
    let is_standard = WORDS.contains(&one.what.as_str());
    let is_name = |name: &String| (1..=MAX_NAME).contains(&name.chars().count());
    let is_taken = |(name, taken): (&String, &Taken)| {
        is_field(name) && (!is_standard || is_known(name, *taken))
    };
    (is_standard || is_own_word(&one.what))
        && KIT_ICONS.lines().any(|icon| icon == one.icon)
        && is_path(&one.path)
        && one.names.contains_key("en")
        && one.names.values().all(is_name)
        && (1..=MAX_FIELDS).contains(&one.takes.len())
        && one.takes.iter().all(is_taken)
        && one.takes.values().filter(|taken| taken.is_file()).count() <= 1
        && one.needs.iter().all(|name| one.takes.contains_key(name))
}

pub fn check(project: &Project, begins: &[Begins], imports: &[String]) -> Result<()> {
    if begins.is_empty() {
        return Ok(());
    }
    if !project.root.join("page").join("index.tsx").is_file() {
        return Err(messages::beginning_needs_a_page());
    }
    let words: BTreeSet<&str> = begins.iter().map(|one| one.what.as_str()).collect();
    if begins.len() > MAX_SECTIONS || words.len() < begins.len() {
        return Err(messages::too_many_begins());
    }
    if let Some(wrong) = begins.iter().find(|one| !is_begin(one)) {
        return Err(messages::bad_begins(&wrong.what));
    }
    let opens_files = begins
        .iter()
        .any(|one| one.takes.values().any(|taken| *taken == Taken::Files));
    if opens_files && !imports.iter().any(|name| name.starts_with(FILES)) {
        return Err(messages::begun_files_need_files());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event() -> Begins {
        toml::from_str(
            r#"
            what = "event"
            icon = "calendar"
            path = "/?new=1"
            names = { en = "Create event", de = "Termin erstellen" }
            takes = { title = "line", from = "moment", people = "people", files = "files" }
            "#,
        )
        .expect("a section")
    }

    fn with(name: &str, taken: Taken) -> Begins {
        let mut one = event();
        one.takes.insert(name.into(), taken);
        one
    }

    #[test]
    fn a_word_of_the_kit_has_the_fields_of_the_kit() {
        assert!(is_begin(&event()));
        assert!(is_begin(&with("files", Taken::Copies)));
        assert!(!is_begin(&with("title", Taken::Text)));
        assert!(!is_begin(&with("colour", Taken::Line)));
    }

    #[test]
    fn a_word_of_ones_own_has_any_fields() {
        let own = |what: &str| Begins {
            what: what.into(),
            ..with("caseNumber", Taken::Line)
        };

        assert!(is_begin(&own("cases:case")));
        for what in ["case", "cases:", ":case", "cases:Case", "a:b:c", "Event"] {
            assert!(!is_begin(&own(what)), "{what}");
        }
    }

    #[test]
    fn one_field_holds_files() {
        let two = Begins {
            what: "cases:case".into(),
            ..with("evidence", Taken::Copies)
        };

        assert!(!is_begin(&two));
    }

    #[test]
    fn a_path_stays_inside_the_app() {
        assert!(is_path("/") && is_path("/?new=1") && is_path("/issues/new"));
        for path in [
            "",
            "new",
            "//other.example",
            "/../admin",
            "/a b",
            "/#x",
            "/{file}",
        ] {
            assert!(!is_path(path), "{path}");
        }
    }

    #[test]
    fn what_is_needed_is_taken() {
        let needing = |name: &str| Begins {
            needs: vec![name.into()],
            ..event()
        };

        assert!(is_begin(&needing("people")));
        assert!(!is_begin(&needing("phone")));
    }

    #[test]
    fn a_name_in_english_and_an_icon_of_the_kit() {
        let mut nameless = event();
        nameless.names.remove("en");
        let unknown = Begins {
            icon: "unicorn".into(),
            ..event()
        };

        assert!(!is_begin(&nameless) && !is_begin(&unknown));
    }

    #[test]
    fn a_section_is_written_and_read_the_same() {
        let one = Begins {
            needs: vec!["people".into()],
            ..event()
        };
        let text = toml::to_string(&one).expect("a text");

        assert_eq!(toml::from_str::<Begins>(&text).expect("a section"), one);
    }
}
