//! `acloud-plugin dev` long after it signed in, when a.cloud asks its
//! administrator to confirm the password again.
//!
//! `ACLOUD_BINARY=<program> ACLOUD_TEST_SERVER_DATABASE=<empty database> cargo test -p acloud-cli --test dev_confirms -- --ignored`

mod common;
mod running;

use acloud_cli::dev::session::Session;
use common::{TestResult, Workshop};
use postgres::{Client, NoTls};
use running::{Developing, SERVER, program, signed_in};
use serde_json::json;

const RUNNING: &str = "Running after";
const AGED: &str = r#"UPDATE laravel.sessions
    SET payload = regexp_replace(payload, '("confirmed":)[0-9]+', '\11')
    WHERE payload LIKE '%"confirmed":%'"#;

#[test]
#[ignore = "needs a.cloud: its program in ACLOUD_BINARY or a built checkout in ACLOUD_SOURCE, and an empty ACLOUD_TEST_SERVER_DATABASE"]
fn a_change_is_installed_after_the_confirmation_ran_out() -> TestResult {
    let database = std::env::var("ACLOUD_TEST_SERVER_DATABASE")?;
    let workshop = Workshop::new("confirms")?;
    workshop.succeed("", &["new", "notes"]);
    let program = program()?;
    let developing = Developing::start(&workshop, "notes", &["dev", "--binary", &program])?;
    developing.until(RUNNING)?;
    let password = workshop.file(".acloud/dev/notes/password")?;
    let mut foreign = Session::new(SERVER, signed_in(&password)?.cookies);

    let aged = Client::connect(&database, NoTls)?.execute(AGED, &[])?;
    let refused = foreign.post(
        "/store/apps/notes/install",
        &json!({
            "registryId": "development-notes",
            "sha256": "0".repeat(64),
            "expectedRevision": 0,
            "permissions": [],
            "connections": [],
            "subscriptions": [],
            "choices": [],
            "turnOn": true,
        }),
    )?;
    let path = workshop.root.join("notes/page/index.tsx");
    let page = workshop.file("notes/page/index.tsx")?;
    std::fs::write(path, page.replace("notes: 'Notes'", "notes: 'Later'"))?;

    let said = developing.until(RUNNING)?;

    assert!(aged >= 2, "{aged}");
    assert_eq!(refused.reason(), "confirmation_required");
    assert!(
        !said.iter().any(|line| line.contains(password.trim())),
        "{said:?}"
    );
    developing.interrupt()
}
