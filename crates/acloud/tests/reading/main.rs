#![cfg(feature = "testing")]
//! What a tool that only reads may not do, by the list the server keeps.

mod calls;
mod list;
mod uploads;

use std::collections::BTreeSet;
use std::fs;

use acloud::tools::run;
use acloud::{Error, Result};
use wit_parser::Resolve;

fn every_function() -> Result<BTreeSet<(String, String)>> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../wit/platform");
    let mut resolve = Resolve::default();
    resolve.push_dir(folder).map_err(Error::internal)?;
    let mut found = BTreeSet::new();
    for (_, interface) in resolve.interfaces.iter() {
        let Some(name) = &interface.name else {
            continue;
        };
        for function in interface.functions.keys() {
            found.insert((name.clone(), function.clone()));
        }
    }
    Ok(found)
}

fn named(list: &[(&str, &[&str])]) -> Vec<(String, String)> {
    list.iter()
        .flat_map(|(name, functions)| {
            functions
                .iter()
                .map(|function| ((*name).to_owned(), (*function).to_owned()))
        })
        .collect()
}

fn status(read_only: bool, work: impl FnOnce() -> Result<()>) -> Option<u16> {
    run(read_only, work)
        .err()
        .map(|error| error.kind().status())
}

#[test]
fn every_function_of_the_platform_is_named_as_reading_or_changing() -> Result<()> {
    let mut decided = named(list::READING);
    decided.extend(named(list::CHANGING));
    decided.extend(named(list::DECIDED_BY_ARGUMENTS));
    decided.extend(named(list::NOT_ON_THE_CLOUD_YET));
    decided.extend(named(list::PROVIDED_BY_PLUGINS));
    let listed: BTreeSet<(String, String)> = decided.iter().cloned().collect();
    assert_eq!(listed.len(), decided.len(), "a function is listed twice");

    let existing = every_function()?;

    let forgotten: Vec<_> = existing.difference(&listed).collect();
    let gone: Vec<_> = listed.difference(&existing).collect();
    assert!(forgotten.is_empty(), "name these: {forgotten:?}");
    assert!(gone.is_empty(), "these do not exist: {gone:?}");
    Ok(())
}

#[test]
fn a_tool_that_reads_is_refused_every_change() {
    let mut open = Vec::new();
    let mut refused = named(list::CHANGING);
    if cfg!(feature = "drafts") {
        refused.extend(named(list::NOT_ON_THE_CLOUD_YET));
    }
    for (interface, function) in refused {
        let name = format!("{interface}.{function}");
        let (first, second) = (uploads::started(), uploads::started());
        let while_reading = status(true, || calls::call(&name, first));
        let while_writing = status(false, || calls::call(&name, second));
        if !matches!(while_reading, Some(403 | 500)) || while_writing != Some(503) {
            open.push((name, while_reading, while_writing));
        }
    }
    assert!(open.is_empty(), "not refused: {open:?}");
}

#[test]
fn the_lines_of_the_home_page_are_refused_every_change() {
    let at = acloud::Timestamp::now();
    let mut open = Vec::new();
    for (interface, function) in named(list::CHANGING) {
        let name = format!("{interface}.{function}");
        let upload = uploads::started();
        let answer = acloud::shell::agenda(at, at, 1, |_, _, _| {
            let refused = calls::call(&name, upload).err();
            Ok(match refused.map(|error| error.kind().status()) {
                Some(403 | 500) => Vec::new(),
                _ => vec![left_open(at)?],
            })
        });
        if !answer.is_ok_and(|lines| lines.is_empty()) {
            open.push(name);
        }
    }
    assert!(open.is_empty(), "not refused: {open:?}");
}

fn left_open(at: acloud::Timestamp) -> Result<acloud::shell::AgendaEntry> {
    Ok(acloud::shell::AgendaEntry {
        about: acloud::Subject::new("note", 1),
        title: String::new(),
        detail: String::new(),
        path: String::new(),
        starts_at: Some(at),
    })
}

#[test]
fn a_tool_that_reads_may_only_get_from_outside() {
    let get = status(true, || calls::fetch(acloud::fetch::get("https://a.test")));
    let post = status(true, || calls::fetch(acloud::fetch::post("https://a.test")));
    let writing = status(false, || {
        calls::fetch(acloud::fetch::post("https://a.test"))
    });

    assert_eq!((get, post, writing), (Some(503), Some(403), Some(503)));
}

#[test]
#[ignore = "needs a checkout of a.cloud in ACLOUD_SOURCE"]
fn the_list_is_the_one_the_cloud_keeps() -> Result<()> {
    let cloud = std::env::var("ACLOUD_SOURCE").map_err(Error::internal)?;
    let read = |file: &str| {
        fs::read_to_string(format!("{cloud}/crates/platform/src/{file}")).map_err(Error::internal)
    };
    let theirs = |file: &str, from: &str, to: &str| -> Result<Vec<String>> {
        let source = read(file)?;
        let list = source
            .split_once(from)
            .and_then(|(_, rest)| rest.split_once(to));
        let (list, _) = list.ok_or_else(|| Error::internal("the list has moved"))?;
        Ok(list
            .split('"')
            .skip(1)
            .step_by(2)
            .map(str::to_owned)
            .collect())
    };
    let ours = |list: &[(&str, &[&str])]| -> Vec<String> {
        list.iter()
            .flat_map(|(name, functions)| [*name].into_iter().chain(functions.iter().copied()))
            .map(str::to_owned)
            .collect()
    };

    let reading = theirs("reading/tests.rs", "const READ_BEFORE_THE_SPLIT", "];\n\n")?;

    assert_eq!(ours(list::READING), reading);
    Ok(())
}
