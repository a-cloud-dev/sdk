//! What people see: a handler names a view of the page and hands it typed
//! properties, or sends the person somewhere else, or says what is wrong with
//! what they typed.
//!
//! Write the handlers in a module marked [`pages`](macro@crate::pages).

mod text;

use std::cell::RefCell;

use serde::Serialize;

use crate::blobs::Blob;
use crate::http::{Method, Request};
use crate::{Error, ErrorKind, Result, Subject, db};
pub use text::{FormattedText, Picture, Shown};

/// What one saved document of a `RichText` holds, in bytes of its JSON. The
/// editor keeps to it, so a plugin that checks a document compares with this.
pub const DOCUMENT_BYTES: usize = 230 * 1024;

/// The properties of a view. `#[acloud::view]` implements it: the name of the
/// struct is the name of the view in `definePlugin`.
pub trait View: Serialize {
    const NAME: &'static str;
}

/// How the browser gets a file of a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presentation {
    Inline,
    Thumbnail,
    Download,
}

/// A file a component of the page names by `key`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownFile {
    pub key: String,
    pub source: FileSource,
    pub presentation: Presentation,
}

/// Where the bytes of a shown file are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileSource {
    /// A blob of the plugin, by its id.
    Blob(String),
    /// A Drive entry the person chose for the plugin, shown in its newest version.
    File(String),
}

/// Which properties are loaded again when something changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Watch {
    pub about: Subject,
    pub only: Vec<String>,
}

/// A view with its properties.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Screen {
    pub name: String,
    pub props: String,
    pub files: Vec<ShownFile>,
    pub watch: Vec<Watch>,
}

/// What a page handler answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Page(Screen),
    Redirect(String),
    /// A value for the caller, as JSON.
    Data(String),
    /// Done, and nothing is loaded again.
    Done,
    /// Field and reason. The empty field is for the form as a whole.
    Invalid(Vec<(String, String)>),
    NotFound,
    Denied,
    Failed,
}

impl Answer {
    /// Gives the page a file, shown to this person only. The browser asks for it
    /// later, so the blob has to be kept (`blobs::keep`). Does nothing for an
    /// answer that is not a page.
    pub fn file(self, key: &str, blob: &Blob, presentation: Presentation) -> Self {
        self.shown(key, FileSource::Blob(blob.id.clone()), presentation)
    }

    /// The same as [`Answer::file`] for a blob the plugin only knows by its id,
    /// such as one it noted in a table. It has to be kept.
    pub fn kept_file(self, key: &str, id: &str, presentation: Presentation) -> Self {
        self.shown(key, FileSource::Blob(id.to_owned()), presentation)
    }

    /// Gives the page a Drive file or picture this person chose for the plugin,
    /// by the id of its entry. It is checked again when the browser asks for it.
    pub fn drive_file(self, key: &str, id: &str, presentation: Presentation) -> Self {
        self.shown(key, FileSource::File(id.to_owned()), presentation)
    }

    fn shown(mut self, key: &str, source: FileSource, presentation: Presentation) -> Self {
        if let Self::Page(screen) = &mut self {
            screen.files.push(ShownFile {
                key: key.to_owned(),
                source,
                presentation,
            });
        }
        self
    }

    /// Loads the properties `only` again when `about` changes. See
    /// [`live`](crate::live).
    pub fn watch(mut self, about: impl Into<Subject>, only: &[&str]) -> Self {
        if let Self::Page(screen) = &mut self {
            screen.watch.push(Watch {
                about: about.into(),
                only: only.iter().map(|name| (*name).to_owned()).collect(),
            });
        }
        self
    }
}

thread_local! {
    static VISIT: RefCell<(Vec<Blob>, Option<String>)> = const { RefCell::new((Vec::new(), None)) };
    static ONLY: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Whether the page gets this property. A visit with `only` and a change that
/// was watched ask for some of them, and the others are thrown away, so ask
/// before you read what takes long:
///
/// ```
/// # use acloud::pages;
/// # fn known_labels() -> acloud::Result<Vec<String>> { Ok(Vec::new()) }
/// # fn list() -> acloud::Result<()> {
/// let labels = if pages::wants("labels") { known_labels()? } else { Vec::new() };
/// # Ok(())
/// # }
/// ```
pub fn wants(property: &str) -> bool {
    ONLY.with_borrow(|only| only.is_empty() || only.iter().any(|name| name == property))
}

/// The files the person sent with this request, already stored. Keep what
/// should stay.
pub fn files() -> Vec<Blob> {
    VISIT.with_borrow(|(files, _)| files.clone())
}

/// On a public page: a random id of this browser session, for people without an
/// account.
pub fn visitor() -> Option<String> {
    VISIT.with_borrow(|(_, visitor)| visitor.clone())
}

/// What the server asks a page handler.
#[doc(hidden)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Visit {
    pub method: Method,
    pub path: String,
    pub query: String,
    pub input: String,
    pub files: Vec<Blob>,
    pub only: Vec<String>,
    pub visitor: Option<String>,
}

impl Visit {
    #[doc(hidden)]
    pub fn handed(
        method: Method,
        path: String,
        query: String,
        input: String,
        files: Vec<Blob>,
        only: Vec<String>,
        visitor: Option<String>,
    ) -> Self {
        Self {
            method,
            path,
            query,
            input,
            files,
            only,
            visitor,
        }
    }
}

/// Shows a view.
pub fn show<V: View>(view: &V) -> Result<Answer> {
    Ok(Answer::Page(Screen {
        name: V::NAME.to_owned(),
        props: serde_json::to_string(view)?,
        files: text::take_shown(),
        ..Screen::default()
    }))
}

/// Hands a value to the code of the page that asked.
pub fn data(value: &impl Serialize) -> Result<Answer> {
    Ok(Answer::Data(serde_json::to_string(value)?))
}

/// Says it is done, without loading anything again.
pub fn done() -> Answer {
    Answer::Done
}

/// Sends the person to another page of the plugin.
pub fn redirect(path: impl Into<String>) -> Answer {
    Answer::Redirect(path.into())
}

/// Says what is wrong with one field. Nothing of this request is saved.
pub fn invalid(field: &str, reason: impl Into<String>) -> Answer {
    Answer::Invalid(vec![(field.to_owned(), reason.into())])
}

fn refused(error: Error) -> Answer {
    match error.kind() {
        ErrorKind::NotFound => Answer::NotFound,
        ErrorKind::Denied => Answer::Denied,
        ErrorKind::Invalid | ErrorKind::Conflict | ErrorKind::Limit => invalid("", error.message()),
        ErrorKind::Unavailable | ErrorKind::Internal => {
            crate::handler::failed(error);
            Answer::Failed
        }
    }
}

/// Runs one handler like a request. Field errors save nothing.
#[doc(hidden)]
pub fn run(read_only: bool, work: impl FnOnce() -> Result<Answer>) -> Answer {
    let mut fields = None;
    let outcome = db::run(read_only, || match work()? {
        Answer::Invalid(found) => {
            fields = Some(found);
            Err(Error::not_found())
        }
        answer => Ok(answer),
    });
    match fields {
        Some(fields) => Answer::Invalid(fields),
        None => outcome.unwrap_or_else(refused),
    }
}

/// Keeps the properties a partial reload asks for.
fn only(props: String, wanted: &[String]) -> String {
    match serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&props) {
        Ok(mut found) => {
            found.retain(|name, _| wanted.contains(name));
            serde_json::Value::Object(found).to_string()
        }
        Err(_) => props,
    }
}

#[doc(hidden)]
pub fn handle(visit: Visit, route: fn(&Request) -> Option<Answer>) -> Answer {
    let request = Request {
        method: visit.method,
        path: visit.path,
        query: visit.query,
        headers: Vec::new(),
        body: visit.input.into_bytes(),
        upload: None,
    };
    VISIT.set((visit.files, visit.visitor));
    ONLY.set(visit.only.clone());
    text::take_shown();
    match route(&request) {
        Some(Answer::Page(screen)) if !visit.only.is_empty() => Answer::Page(Screen {
            props: only(screen.props, &visit.only),
            ..screen
        }),
        Some(answer) => answer,
        None => Answer::NotFound,
    }
}

#[cfg(test)]
mod shown_tests {
    use super::*;

    #[test]
    fn a_drive_file_is_named_by_its_entry() {
        let answer =
            Answer::Page(Screen::default()).drive_file("plan", "41", Presentation::Download);

        let Answer::Page(screen) = answer else {
            panic!("a page stays a page");
        };
        assert_eq!(screen.files[0].source, FileSource::File("41".to_owned()));
    }
}
