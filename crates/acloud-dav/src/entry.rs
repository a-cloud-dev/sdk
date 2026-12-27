use crate::name::{Name, names};
use crate::xml::{close, escape_into, int_element, open, raw_element, text_element};

/// The value of one property.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Text(String),
    Number(i64),
    /// One or more addresses, each in its own `href`.
    Href(Vec<String>),
    /// XML as it stands in the answer. What a person wrote goes through
    /// [`xml::escape_into`](crate::xml::escape_into) first.
    Markup(String),
}

impl Value {
    pub(crate) fn write(&self, name: Name, out: &mut String) {
        match self {
            Self::Text(text) => text_element(out, name.tag, text),
            Self::Number(number) => int_element(out, name.tag, *number),
            Self::Markup(markup) => raw_element(out, name.tag, markup),
            Self::Href(all) => {
                open(out, name.tag);
                all.iter()
                    .for_each(|href| text_element(out, "d:href", href));
                close(out, name.tag);
            }
        }
    }
}

/// One thing in the tree, a folder or a file, with what is known about it
/// without asking the database again.
#[derive(Clone, Debug, Default)]
pub struct Entry {
    pub(crate) name: String,
    pub(crate) is_folder: bool,
    pub(crate) size: u64,
    pub(crate) props: Vec<(Name, Value)>,
    pub(crate) later: Vec<Name>,
    pub(crate) reports: Vec<Name>,
}

impl Entry {
    /// A folder people read as `title`. [`named`](Self::named) gives the part
    /// of its address.
    pub fn folder(title: &str) -> Self {
        let entry = Self {
            is_folder: true,
            ..Self::default()
        };
        entry
            .prop(
                names::RESOURCE_TYPE,
                Value::Markup("<d:collection/>".to_owned()),
            )
            .prop(names::DISPLAY_NAME, Value::Text(title.to_owned()))
    }

    pub fn file(name: &str, etag: &str, content_type: &str, size: u64) -> Self {
        let entry = Self {
            name: name.to_owned(),
            size,
            ..Self::default()
        };
        let mut quoted = String::from("\"");
        escape_into(&mut quoted, etag);
        quoted.push('"');
        entry
            .prop(names::ETAG, Value::Markup(quoted.replace("&quot;", "\"")))
            .prop(
                names::CONTENT_LENGTH,
                Value::Number(i64::try_from(size).unwrap_or(i64::MAX)),
            )
            .prop(names::CONTENT_TYPE, Value::Text(content_type.to_owned()))
    }

    /// The last part of its address, not yet encoded.
    pub fn named(mut self, name: &str) -> Self {
        name.clone_into(&mut self.name);
        self
    }

    /// Sets a property, replacing what was there under the same name.
    pub fn prop(mut self, name: Name, value: Value) -> Self {
        match self.props.iter_mut().find(|(one, _)| *one == name) {
            Some(held) => held.1 = value,
            None => self.props.push((name, value)),
        }
        self
    }

    pub fn modified(self, seconds: i64) -> Self {
        let date = acloud_date(seconds);
        self.prop(names::LAST_MODIFIED, Value::Text(date))
    }

    /// A property that costs a query or is large. When a program asks for it,
    /// [`Tree::values`](crate::Tree::values) gets all such entries at once.
    pub fn later(mut self, name: Name) -> Self {
        self.props.retain(|(one, _)| *one != name);
        self.later.push(name);
        self
    }

    /// What a folder is besides a folder, such as `<cal:calendar/>`.
    pub fn kind(self, markup: &str) -> Self {
        let value = Value::Markup(format!("<d:collection/>{markup}"));
        self.prop(names::RESOURCE_TYPE, value)
    }

    /// The account of the person it belongs to.
    pub fn owner(self, account: &str) -> Self {
        let value = Value::Href(vec![crate::principal(account)]);
        self.prop(names::OWNER, value)
    }

    /// What the caller may do with it.
    pub fn writable(self, writable: bool) -> Self {
        let all = [
            "read",
            "write",
            "write-properties",
            "write-content",
            "bind",
            "unbind",
        ];
        let allowed = if writable { &all[..] } else { &all[..1] };
        let markup = allowed
            .iter()
            .map(|one| format!("<d:privilege><d:{one}/></d:privilege>"))
            .collect();
        self.prop(names::PRIVILEGES, Value::Markup(markup))
    }

    /// The folder can be synchronised; `token` changes whenever its content does.
    pub fn synced(self, token: &str) -> Self {
        let token = Value::Text(crate::report::token(token));
        self.prop(names::SYNC_TOKEN, token.clone())
            .prop(names::CTAG, token)
            .reports(&[Name::new(crate::DAV, "d:sync-collection")])
    }

    /// The reports [`Tree::report`](crate::Tree::report) answers for this folder,
    /// and [`Dav::multiget`](crate::Dav::multiget).
    pub fn reports(mut self, reports: &[Name]) -> Self {
        for one in reports {
            if !self.reports.contains(one) {
                self.reports.push(*one);
            }
        }
        let markup = self
            .reports
            .iter()
            .map(|one| {
                format!(
                    "<d:supported-report><d:report><{}/></d:report></d:supported-report>",
                    one.tag
                )
            })
            .collect();
        self.prop(names::SUPPORTED_REPORTS, Value::Markup(markup))
    }
}

const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// A time as HTTP writes it. Civil from days after Howard Hinnant.
pub(crate) fn acloud_date(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let of_era = shifted.rem_euclid(146_097);
    let year_of_era = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    let weekday = usize::try_from(days.rem_euclid(7)).unwrap_or_default();
    let month = usize::try_from(month - 1).unwrap_or_default();
    let time = seconds.rem_euclid(86_400);
    format!(
        "{}, {day:02} {} {year:04} {:02}:{:02}:{:02} GMT",
        DAYS[weekday],
        MONTHS[month],
        time / 3_600,
        time / 60 % 60,
        time % 60
    )
}

/// The content of a file.
#[derive(Clone, Debug)]
pub struct File {
    pub(crate) content_type: String,
    pub(crate) etag: String,
    pub(crate) body: Vec<u8>,
    pub(crate) modified: Option<i64>,
}

impl File {
    pub fn new(content_type: &str, etag: impl Into<String>, body: impl Into<Vec<u8>>) -> Self {
        Self {
            content_type: content_type.to_owned(),
            etag: etag.into(),
            body: body.into(),
            modified: None,
        }
    }

    pub fn modified(mut self, seconds: i64) -> Self {
        self.modified = Some(seconds);
        self
    }
}

/// What a write left behind.
#[derive(Clone, Debug)]
pub struct Saved {
    pub(crate) etag: Option<String>,
    pub(crate) is_new: bool,
}

impl Saved {
    pub fn created(etag: impl Into<String>) -> Self {
        Self {
            etag: Some(etag.into()),
            is_new: true,
        }
    }

    pub fn replaced(etag: impl Into<String>) -> Self {
        Self {
            etag: Some(etag.into()),
            is_new: false,
        }
    }

    /// The stored bytes differ from the sent ones, so the program has to read
    /// them back: no etag is told.
    pub fn changed(mut self) -> Self {
        self.etag = None;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::acloud_date;

    #[test]
    fn dates_are_written_as_the_web_wants_them() {
        assert_eq!(acloud_date(784_111_777), "Sun, 06 Nov 1994 08:49:37 GMT");
        assert_eq!(acloud_date(1_798_100_000), "Thu, 24 Dec 2026 08:13:20 GMT");
    }
}
