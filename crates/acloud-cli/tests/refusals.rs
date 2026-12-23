mod common;
mod running;

use std::time::Instant;

use common::{TestResult, Workshop};
use running::{Developing, PATIENCE, signed_in};
use serde_json::{Value, json};

#[path = "../../acloud/tests/refusals/table.rs"]
mod table;

const PLUGIN: &str = include_str!("../../acloud/tests/refusals/plugin.rs");
const MIGRATION: &str = include_str!("../../acloud/tests/refusals/migrations/0001_initial.sql");

#[test]
#[ignore = "needs ACLOUD_TEST_SERVER_BINARY, _HOME and an empty _DATABASE"]
fn a_running_server_refuses_what_the_local_one_refuses() -> TestResult {
    let workshop = Workshop::new("refusals")?;
    let folder = workshop.plugin("notes", PLUGIN)?;
    std::fs::create_dir_all(folder.join("migrations"))?;
    std::fs::write(folder.join("migrations/0001_initial.sql"), MIGRATION)?;
    std::fs::write(
        folder.join("plugin.toml"),
        "[fetch]\nhosts = [\"example.org\"]\n\n[notifications.note]\nen = \"A note\"\nde = \"Eine Notiz\"\n",
    )?;
    let program = std::env::var("ACLOUD_TEST_SERVER_BINARY")?;
    let developing = Developing::start(&workshop, "notes", &["dev", "--binary", &program])?;
    developing.until("Running after")?;
    let password = std::fs::read_to_string(workshop.config().join("dev/notes/password"))?;
    let mut session = signed_in(&password)?;

    let mut answered = Vec::new();
    for &(name, _) in table::ASKED {
        let path = format!("/plugins/notes/api/cases/{name}");
        answered.push((name, session.post(&path, &json!(null))?.status));
    }
    assert_eq!(answered, table::ASKED);

    for (name, _) in table::QUEUED {
        let path = format!("/plugins/notes/api/queued/{name}");
        assert_eq!(session.post(&path, &json!(null))?.status, 204, "{name}");
    }
    let started = Instant::now();
    let mut outcomes = Value::Null;
    while outcomes.as_array().map_or(0, Vec::len) < table::QUEUED.len() {
        assert!(started.elapsed() < PATIENCE, "the jobs did not run");
        std::thread::sleep(std::time::Duration::from_millis(200));
        outcomes = session.get("/plugins/notes/api/outcomes")?.body;
    }
    for &(name, status) in table::QUEUED {
        let expected = json!([name, status]);
        let all = outcomes.as_array().ok_or("no outcomes")?;
        assert!(all.contains(&expected), "{name}: {outcomes}");
    }
    developing.interrupt()?;
    Ok(())
}
