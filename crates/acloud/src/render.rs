//! Turns the content of the component `RichText` into a document.

use std::panic::Location;

use serde::Serialize;

use crate::blobs::Blob;
use crate::{Result, error::at, host};

#[derive(serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Pdf,
    Docx,
}

impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Docx => "docx",
        }
    }

    pub fn media_type(self) -> &'static str {
        match self {
            Self::Pdf => "application/pdf",
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        }
    }
}

/// Renders `content` with the images it shows. The answer is a new blob, to
/// keep or to hand to the person.
#[track_caller]
pub fn document(
    name: &str,
    content: &impl Serialize,
    images: &[Blob],
    format: Format,
) -> Result<Blob> {
    let location = Location::caller();
    let content = serde_json::to_string(content)?;
    let images: Vec<String> = images.iter().map(|image| image.id.clone()).collect();
    at(host::render(name, &content, &images, format), location)
}
