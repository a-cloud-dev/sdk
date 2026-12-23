#![cfg(feature = "testing")]
//! The cases of `refusals/`, answered by the local server. The same plugin and
//! table run against a real server in `acloud-cli`.

use std::path::Path;

use acloud::prelude::*;
use acloud::testing::TestApp;

#[path = "refusals/plugin.rs"]
mod plugin;
#[path = "refusals/table.rs"]
mod table;

fn app() -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/refusals"))
}

#[test]
fn a_person_is_refused_where_the_server_refuses() -> Result<()> {
    let mut app = app()?;

    let answered: Vec<(&str, u16)> = table::ASKED
        .iter()
        .map(|&(name, _)| {
            let answer = app.post(&format!("/cases/{name}"), &());
            (name, answer.status)
        })
        .collect();

    assert_eq!(answered, table::ASKED);
    Ok(())
}

#[test]
fn a_job_is_refused_where_the_server_refuses() -> Result<()> {
    let mut app = app()?;
    for (name, _) in table::QUEUED {
        let queued = app.post(&format!("/queued/{name}"), &());
        assert_eq!(queued.status, 204, "{name}");
    }

    app.run_jobs()?;
    let outcomes: Vec<(String, u16)> =
        app.get("/outcomes")
            .json()?
            .as_array()
            .map_or_else(Vec::new, |all| {
                all.iter()
                    .filter_map(|one| {
                        let status = u16::try_from(one[1].as_u64()?).ok()?;
                        Some((one[0].as_str()?.to_owned(), status))
                    })
                    .collect()
            });

    let expected: Vec<_> = table::QUEUED
        .iter()
        .map(|&(name, status)| (name.to_owned(), status))
        .collect();
    assert_eq!(outcomes, expected);
    Ok(())
}
