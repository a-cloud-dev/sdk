//! `acloud-plugin dev` with a new plugin and a real a.cloud, which needs nothing
//! but its program: the source is added, the plugin installed, updated once and
//! withdrawn.
//!
//! `ACLOUD_BINARY=<program> cargo test -p acloud-cli --test dev_rounds -- --ignored`

mod common;
mod running;

use acloud_cli::dev::session::Session;
use common::{TestResult, Workshop};
use running::{Developing, program, signed_in};
use serde_json::Value;

fn development_source(session: &mut Session) -> Result<Value, Box<dyn std::error::Error>> {
    let store = session.props("/admin/store")?;
    let sources = store["store"]["registries"].as_array();
    let ours = sources
        .into_iter()
        .flatten()
        .find(|source| source["name"] == "Development notes");
    Ok(ours.cloned().unwrap_or_default())
}

fn bundle(session: &mut Session) -> Result<String, Box<dyn std::error::Error>> {
    let page = session.props("/apps/notes")?;
    let address = page["plugin"]["bundle"].as_str().ok_or("no page")?;
    let (status, script) = session.open(address)?;
    assert_eq!(status, 200, "{address}");
    Ok(script)
}

#[test]
#[ignore = "needs a.cloud: its program in ACLOUD_BINARY or a built checkout in ACLOUD_SOURCE"]
fn a_plugin_is_offered_installed_updated_and_withdrawn() -> TestResult {
    let workshop = Workshop::new("rounds")?;
    workshop.succeed("", &["new", "notes"]);
    let developing = Developing::start(&workshop, "notes", &["dev", "--binary", &program()?])?;
    developing.until("Running after")?;
    let password = std::fs::read_to_string(workshop.config().join("dev/notes/password"))?;
    let mut session = signed_in(&password)?;

    let source = development_source(&mut session)?;
    assert_eq!(source["pluginCount"], 1, "{source}");
    assert!(source["syncError"].is_null(), "{source}");
    assert!(!bundle(&mut session)?.contains("Shopping"));

    let page = workshop.file("notes/page/index.tsx")?;
    let changed = page.replace("notes: 'Notes'", "notes: 'Shopping'");
    std::fs::write(workshop.root.join("notes/page/index.tsx"), changed)?;
    developing.until("Running after")?;
    assert!(bundle(&mut session)?.contains("Shopping"));

    developing.interrupt()
}
