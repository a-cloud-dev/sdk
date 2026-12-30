//! The sizes the server refuses, so that a local test refuses them too.

use std::collections::BTreeSet;

use crate::Subject;
use crate::host::{Answer, Fault, FaultKind};
use crate::notifications::Notification;
use crate::search::Entry;

const ID: usize = 200;
const PATH: usize = 400;
const SUBJECTS: usize = 10;
const TITLE: usize = 300;
const TEXT: usize = 64 * 1024;
const ARGUMENTS: usize = 2048;
const RECIPIENTS: usize = 500;
const JOB_INPUT: usize = 64 * 1024;
const WAITING_JOBS: usize = 10_000;
const EFFECTS: usize = 1000;
const EFFECT_BYTES: usize = 1024 * 1024;
const DIRECTORY_TEXT: usize = 100;
const LOOKUP: usize = 200;
const ASKED_PEOPLE: usize = 100;

const NEWS_NAME: usize = 200;
const NEWS_TEXT: usize = 4096;
const NEWS_WRITTEN: usize = 7000;

pub(super) fn news(name: &str, text: &str) -> Answer<()> {
    if name.is_empty() || name.len() > NEWS_NAME {
        return invalid("a name to tell is 1 to 200 bytes");
    }
    if name.contains('\0') || text.contains('\0') {
        return invalid("news are text without zero bytes");
    }
    let written = super::sizes::news(name, text).to_string().len();
    if text.len() > NEWS_TEXT || written > NEWS_WRITTEN {
        return invalid("news are at most 4 KiB: save the rest and tell where it is");
    }
    Ok(())
}

fn invalid<T>(message: &str) -> Answer<T> {
    Err(Fault::new(FaultKind::Invalid, message))
}

fn over<T>(message: &str) -> Answer<T> {
    Err(Fault::new(FaultKind::Limit, message))
}

fn at_most(found: usize, most: usize, message: &str) -> Answer<()> {
    if found > most { over(message) } else { Ok(()) }
}

const NAME: usize = 64;
const FILE_NAME: usize = 255;
const MEDIA_TYPE: usize = 127;
const BLOB: usize = 256 * 1024 * 1024;
pub(super) const READ: u32 = 1024 * 1024;
pub(super) const FOUND: u32 = 50;
const PAGE_OF_FILES: u32 = 200;

pub(super) fn page_of_files(limit: u32) -> Answer<()> {
    if (1..=PAGE_OF_FILES).contains(&limit) {
        return Ok(());
    }
    over("a page holds 1 to 200 files")
}

pub(crate) fn name(name: &str) -> Answer<()> {
    let allowed = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b);
    if (1..=NAME).contains(&name.len()) && name.bytes().all(allowed) {
        return Ok(());
    }
    invalid("names are 1 to 64 of a-z 0-9 . _ -")
}

fn label(text: &str, longest: usize) -> bool {
    !text.is_empty() && text.len() <= longest && !text.chars().any(char::is_control)
}

pub(super) fn blob_labels(name: &str, media_type: &str) -> Answer<()> {
    if label(name, FILE_NAME) && label(media_type, MEDIA_TYPE) {
        return Ok(());
    }
    invalid("a blob has a name and a media type")
}

/// What Files refuses as the name of a file.
pub(super) fn file_name(name: &str) -> Answer<()> {
    let lower = name.to_lowercase();
    let forbidden = name.trim().is_empty()
        || name.len() > 250
        || matches!(name, "." | "..")
        || name.contains(['/', '\\'])
        || name.chars().any(char::is_control)
        || lower == ".htaccess"
        || lower.ends_with(".part")
        || lower.ends_with(".filepart");
    if forbidden {
        return invalid("Files does not take this name");
    }
    Ok(())
}

pub(super) fn blob_size(bytes: usize) -> Answer<()> {
    at_most(bytes, BLOB, "a blob is 256 MiB at most")
}

pub(crate) fn id(id: &str) -> Answer<()> {
    if (1..=ID).contains(&id.len()) {
        return Ok(());
    }
    invalid("ids and keys are 1 to 200 bytes")
}

pub(super) fn subject(about: &Subject) -> Answer<()> {
    name(&about.kind)?;
    id(&about.id)
}

fn subjects(about: &[Subject]) -> Answer<()> {
    if about.is_empty() || about.len() > SUBJECTS {
        return invalid("about names 1 to 10 things");
    }
    about.iter().try_for_each(subject)
}

fn path(path: &str) -> Answer<()> {
    if path.starts_with('/') && !path.starts_with("//") && path.len() <= PATH {
        return Ok(());
    }
    invalid("a path starts with one / and is short")
}

pub(super) fn entry(entry: &Entry) -> Answer<()> {
    id(&entry.id)?;
    subjects(&entry.about)?;
    path(&entry.path)?;
    let message = "a title is 300 bytes and a text 64 KiB at most";
    at_most(entry.title.len(), TITLE, message)?;
    at_most(entry.text.len(), TEXT, message)
}

pub(super) fn notification(to: &[String], sent: &Notification) -> Answer<()> {
    subjects(&sent.about)?;
    path(&sent.path)?;
    sent.key.as_deref().map(id).transpose()?;
    let people = to.iter().collect::<BTreeSet<_>>().len();
    at_most(people, RECIPIENTS, "at most 500 recipients")?;
    let arguments = sent.arguments.iter();
    let size = arguments
        .map(|(name, value)| name.len() + value.len())
        .sum();
    at_most(size, ARGUMENTS, "the arguments are too long")
}

pub(super) fn job(input: &str, key: Option<&str>, waiting: usize) -> Answer<()> {
    key.map(id).transpose()?;
    at_most(
        input.len(),
        JOB_INPUT,
        "the input of a job is 64 KiB at most",
    )?;
    at_most(waiting + 1, WAITING_JOBS, "too much work is waiting")
}

/// Whether one more thing fits into what a transaction holds for later.
pub(super) fn room(held: usize, bytes: usize) -> Answer<()> {
    let message = "one transaction holds too much work";
    at_most(held + 1, EFFECTS, message)?;
    at_most(bytes, EFFECT_BYTES, message)
}

pub(super) fn directory_text(text: &str) -> Answer<()> {
    at_most(text.len(), DIRECTORY_TEXT, "the text is too long")
}

pub(super) fn lookup(wanted: usize) -> Answer<()> {
    let message = "at most 200 people and groups in one lookup";
    at_most(wanted, LOOKUP, message)
}

pub(crate) fn asked_people(people: usize) -> Answer<()> {
    at_most(people, ASKED_PEOPLE, "at most 100 people in one question")
}
