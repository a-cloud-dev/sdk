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

fn page_builders(workshop: &Workshop) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let out = std::process::Command::new("ps")
        .args(["-Awwo", "args"])
        .output()?;
    let folder = workshop.root.display().to_string();
    let listed = String::from_utf8_lossy(&out.stdout).into_owned();
    let ours = listed
        .lines()
        .filter(|line| line.contains("ui/bin/build.mjs") && line.contains(&folder));
    Ok(ours.map(str::to_owned).collect())
}

fn gone(workshop: &Workshop) -> Result<bool, Box<dyn std::error::Error>> {
    for _ in 0..50 {
        if page_builders(workshop)?.is_empty() {
            return Ok(true);
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    Ok(false)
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

    let builders = page_builders(&workshop)?;
    assert_eq!(builders.len(), 1, "{builders:?}");
    developing.interrupt()?;
    assert!(gone(&workshop)?, "a page builder outlived a stop");
    Ok(())
}

const TIDY: &str = "    #[get(\"/tidy\")]
    fn tidy() -> Result<Answer> {
        Note::insert(NewNote { title: \"tidied\".to_owned(), done: false })?;
        Ok(redirect(\"/\"))
    }

    #[post(\"/\")]";

fn held(session: &Session, path: &str) -> Result<u16, ureq::Error> {
    let jar: Vec<String> = session
        .cookies
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    let request = agent.get(format!("{}{path}", running::SERVER));
    let answer = request
        .header("Cookie", jar.join("; "))
        .header("X-Begun", "held")
        .call()?;
    Ok(answer.status().as_u16())
}

#[test]
#[ignore = "needs a.cloud: its program in ACLOUD_BINARY or a built checkout in ACLOUD_SOURCE"]
fn a_page_that_writes_while_its_form_is_only_begun_is_named_to_the_author() -> TestResult {
    let workshop = Workshop::new("held")?;
    workshop.succeed("", &["new", "notes"]);
    let source = workshop.file("notes/src/lib.rs")?;
    let source = source.replacen("    #[post(\"/\")]", TIDY, 1);
    std::fs::write(workshop.root.join("notes/src/lib.rs"), source)?;
    let developing = Developing::start(&workshop, "notes", &["dev", "--binary", &program()?])?;
    developing.until("Running after")?;
    let password = std::fs::read_to_string(workshop.config().join("dev/notes/password"))?;
    let session = signed_in(&password)?;

    assert_eq!(held(&session, "/apps/notes/tidy")?, 500);

    let said = developing.until("a GET of /apps/notes that is not its form failed")?;
    assert!(
        said.iter()
            .all(|line| !line.contains("WARN") && !line.contains("tidy")),
        "{said:#?}"
    );
    developing.interrupt()
}
