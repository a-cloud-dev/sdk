//! `acloud-plugin dev` started again, twice at once and for two plugins side by
//! side, each with a real a.cloud.
//!
//! `ACLOUD_BINARY=<program> cargo test -p acloud-cli --test dev_again -- --ignored`

mod common;
mod running;

use acloud_cli::dev::session::Session;
use common::{TestResult, Workshop};
use running::{Developing, program, signed_in, signed_in_at};
use serde_json::Value;

const BESIDE: &str = "http://127.0.0.1:4042";
const BESIDE_PORT: (&str, &str) = ("ACLOUD_DEV_PORT", "4042");
const RUNNING: &str = "Running after";

type Found<T> = Result<T, Box<dyn std::error::Error>>;

fn developing(workshop: &Workshop) -> Found<Developing> {
    let arguments = ["dev", "--binary", &program()?];
    Ok(Developing::start(workshop, "notes", &arguments)?)
}

fn developing_beside(workshop: &Workshop) -> Found<Developing> {
    let arguments = ["dev", "--binary", &program()?];
    let started = Developing::start_with(workshop, "tasks", &arguments, &[BESIDE_PORT]);
    Ok(started?)
}

fn password(workshop: &Workshop, plugin: &str) -> std::io::Result<String> {
    workshop.file(&format!(".acloud/dev/{plugin}/password"))
}

fn sources(session: &mut Session) -> Found<Vec<Value>> {
    let store = session.props("/admin/store")?;
    let all = store["store"]["registries"].as_array().ok_or("no store")?;
    let is_ours = |source: &&Value| {
        source["name"]
            .as_str()
            .is_some_and(|name| name.starts_with("Development "))
    };
    Ok(all.iter().filter(is_ours).cloned().collect())
}

fn heading(workshop: &Workshop, plugin: &str, from: &str, to: &str) -> TestResult {
    let path = format!("{plugin}/page/index.tsx");
    let page = workshop.file(&path)?;
    let changed = page.replace(&format!("notes: '{from}'"), &format!("notes: '{to}'"));
    assert_ne!(page, changed, "{from} is not in the page");
    std::fs::write(workshop.root.join(path), changed)?;
    Ok(())
}

fn bundle(session: &mut Session, plugin: &str) -> Found<String> {
    let page = session.props(&format!("/apps/{plugin}"))?;
    let address = page["plugin"]["bundle"].as_str().ok_or("no page")?;
    Ok(session.open(address)?.1)
}

#[test]
#[ignore = "needs a.cloud: its program in ACLOUD_BINARY or a built checkout in ACLOUD_SOURCE"]
fn a_plugin_goes_on_where_it_stopped_and_beside_another_one() -> TestResult {
    let workshop = Workshop::new("again")?;
    workshop.succeed("", &["new", "notes"]);
    workshop.succeed("", &["new", "tasks"]);

    let first = developing(&workshop)?;
    first.until(RUNNING)?;
    heading(&workshop, "notes", "Notes", "Shopping")?;
    first.until(RUNNING)?;
    let mut session = signed_in(&password(&workshop, "notes")?)?;
    let before = sources(&mut session)?;
    assert_eq!(before.len(), 1, "{before:?}");
    first.interrupt()?;

    let again = developing(&workshop)?;
    again.until(RUNNING)?;
    heading(&workshop, "notes", "Shopping", "Baking")?;
    again.until(RUNNING)?;
    let mut session = signed_in(&password(&workshop, "notes")?)?;
    let after = sources(&mut session)?;
    assert_eq!(after.len(), 1, "{after:?}");
    assert_eq!(after[0]["url"], before[0]["url"]);
    assert!(after[0]["syncError"].is_null(), "{after:?}");
    assert!(bundle(&mut session, "notes")?.contains("Baking"));

    let refused = developing(&workshop)?;
    let said = refused.until("already runs")?;
    assert!(said.iter().any(|line| line.contains("notes")), "{said:?}");
    drop(refused);
    heading(&workshop, "notes", "Baking", "Packing")?;
    again.until(RUNNING)?;
    assert!(bundle(&mut session, "notes")?.contains("Packing"));

    let beside = developing_beside(&workshop)?;
    beside.until(RUNNING)?;
    heading(&workshop, "tasks", "Notes", "Chores")?;
    beside.until(RUNNING)?;
    let mut other = signed_in_at(BESIDE, &password(&workshop, "tasks")?)?;
    assert!(bundle(&mut other, "tasks")?.contains("Chores"));
    assert!(bundle(&mut session, "notes")?.contains("Packing"));
    beside.interrupt()?;
    again.interrupt()
}
