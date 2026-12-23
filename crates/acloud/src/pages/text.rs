//! Formatted text and the pictures in it.
//!
//! The element of the page holds text as data. A picture that was just added
//! stands in it by the id of its upload, which is also the id of the file the
//! request brings. [`FormattedText`] keeps those files, lets the ones go that
//! left the text, and tells the page where each picture is.

use std::cell::RefCell;
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{FileSource, Presentation, ShownFile, files};
use crate::blobs::Blob;
use crate::{Error, Result};

/// How a picture of an upload stands in the text.
const UPLOAD: &str = "upload:";

thread_local! {
    static SHOWN: RefCell<Vec<ShownFile>> = const { RefCell::new(Vec::new()) };
}

/// What the `RichText` element of a page holds, with its pictures. It is a
/// column like any other.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FormattedText {
    value: Value,
    pictures: Vec<Blob>,
}

/// A picture of a text and the file of the page that shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Picture {
    pub src: String,
    pub file: String,
}

/// The properties of a `RichText` element: `<RichText {...view.text} />`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Shown {
    pub value: Value,
    pub images: Vec<Picture>,
}

impl FormattedText {
    /// The text after the element sent `value`. New pictures must be among the
    /// `files` of the request and are kept. Pictures no longer in the text are
    /// released, so `Value::Null` releases all before a row is deleted.
    pub fn edited(&self, value: Value) -> Result<Self> {
        let sent = files();
        let mut pictures = Vec::new();
        for id in uploads(&value) {
            let held = self.pictures.iter().find(|held| held.id == id);
            if let Some(held) = held {
                pictures.push(held.clone());
                continue;
            }
            let new = sent.iter().find(|file| file.id == id).ok_or_else(|| {
                Error::invalid("a picture of the text did not arrive, add it again")
            })?;
            new.keep()?;
            pictures.push(new.clone());
        }
        for gone in self.pictures.iter().filter(|old| !pictures.contains(old)) {
            gone.release()?;
        }
        Ok(Self { value, pictures })
    }

    /// What the view hands to the element. The pictures go to the page with it.
    pub fn shown(&self) -> Shown {
        SHOWN.with_borrow_mut(|shown| {
            for picture in &self.pictures {
                if shown.iter().all(|file| file.key != picture.id) {
                    shown.push(ShownFile {
                        key: picture.id.clone(),
                        source: FileSource::Blob(picture.id.clone()),
                        presentation: Presentation::Inline,
                    });
                }
            }
        });
        let images = self.pictures.iter().map(|picture| Picture {
            src: format!("{UPLOAD}{}", picture.id),
            file: picture.id.clone(),
        });
        Shown {
            value: self.value.clone(),
            images: images.collect(),
        }
    }
}

/// The files the texts of this answer show.
pub(super) fn take_shown() -> Vec<ShownFile> {
    SHOWN.take()
}

/// The ids of the pictures of uploads in a text.
fn uploads(value: &Value) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut open = vec![value];
    while let Some(node) = open.pop() {
        let src = node["attrs"]["src"].as_str();
        if let Some(id) = src.and_then(|src| src.strip_prefix(UPLOAD)) {
            found.insert(id.to_owned());
        }
        open.extend(node["content"].as_array().into_iter().flatten());
    }
    found
}
