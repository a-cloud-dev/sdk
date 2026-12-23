#![cfg(feature = "testing")]
//! A plugin hears what happens to the files it was given, as the server tells it.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use acloud::events::{Delivery, platform};
use acloud::files::Node;
use acloud::prelude::*;
use acloud::testing::TestApp;
use acloud::{blobs, files};

thread_local! {
    static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn note(what: &str, node: &Node) {
    let line = match node {
        Node::File(id) => format!("{what} file {id}"),
        Node::Folder(id) => format!("{what} folder {id}"),
    };
    HEARD.with_borrow_mut(|heard| heard.push(line));
}

#[acloud::events]
mod watching {
    use super::*;

    #[on(platform::FILE_CHANGED)]
    fn changed(node: Node) -> Result<()> {
        note("changed", &node);
        Ok(())
    }

    #[on(platform::FILE_REMOVED)]
    fn removed(node: Node) -> Result<()> {
        note("removed", &node);
        Ok(())
    }

    #[on(platform::FOLDER_WITHDRAWN)]
    fn withdrawn(delivery: Delivery) -> Result<()> {
        note("withdrawn", &Node::Folder(delivery.subject.id));
        Ok(())
    }
}

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app")
}

fn heard(app: &mut TestApp) -> Result<Vec<String>> {
    app.deliver_file_events()?;
    let mut heard = HEARD.take();
    heard.sort();
    Ok(heard)
}

#[test]
fn a_given_folder_tells_what_is_new_changed_and_gone() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let plans = app.stand_ins().add_folder(None, "plans");
    let may = app.stand_ins().add_file(Some(&plans), "may.txt", b"may");
    let other = app.stand_ins().add_file(None, "other.txt", b"x");
    app.stand_ins().give_file("1", &plans, false);
    assert!(heard(&mut app)?.is_empty());

    app.stand_ins().write_file(&may, b"May");
    app.stand_ins().write_file(&may, b"MAY");
    app.stand_ins().write_file(&other, b"y");
    let june = app.stand_ins().add_file(Some(&plans), "june.txt", b"june");
    assert_eq!(
        heard(&mut app)?,
        [
            format!("changed file {may}"),
            format!("changed file {june}")
        ]
    );

    app.stand_ins().write_file(&june, b"June");
    app.stand_ins().remove_file(&june);
    assert_eq!(heard(&mut app)?, [format!("removed file {june}")]);

    app.stand_ins().take_back_file("1", &plans);
    app.stand_ins().write_file(&may, b"later");
    assert_eq!(heard(&mut app)?, [format!("withdrawn folder {plans}")]);
    assert!(heard(&mut app)?.is_empty());
    Ok(())
}

#[test]
fn a_given_file_and_a_removed_folder_are_named_once() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let diary = app.stand_ins().add_file(None, "diary.txt", b"a");
    let plans = app.stand_ins().add_folder(None, "plans");
    app.stand_ins().add_file(Some(&plans), "may.txt", b"may");
    app.stand_ins().give_file("1", &diary, false);
    app.stand_ins().give_file("1", &plans, false);

    app.stand_ins().remove_file(&diary);
    app.stand_ins().remove_file(&plans);

    assert_eq!(
        heard(&mut app)?,
        [
            format!("removed file {diary}"),
            format!("withdrawn folder {plans}")
        ]
    );
    Ok(())
}

#[test]
fn what_the_plugin_writes_is_heard_and_many_changes_become_the_folder() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let plans = app.stand_ins().add_folder(None, "plans");
    app.stand_ins().give_file("1", &plans, true);

    let made = app.run(|| {
        let content = blobs::store("own.txt", "text/plain", b"own")?;
        files::create(&plans, "own.txt", &content)
    })?;
    assert_eq!(heard(&mut app)?, [format!("changed file {}", made.id)]);

    for number in 0..501 {
        app.stand_ins()
            .add_file(Some(&plans), &format!("{number}"), b"x");
    }
    assert_eq!(heard(&mut app)?, [format!("changed folder {plans}")]);
    Ok(())
}

#[test]
fn an_event_can_be_raised_by_hand() -> Result<()> {
    let mut app = TestApp::start(folder())?;

    app.deliver(platform::FILE_CHANGED, "7")?;

    assert_eq!(HEARD.take(), ["changed file 7"]);
    Ok(())
}
