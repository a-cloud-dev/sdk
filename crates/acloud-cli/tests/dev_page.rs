//! A new plugin with files, from an empty folder to its page in a real a.cloud:
//! a file is uploaded, sent with the form and read back through its link.

mod common;
mod running;

use acloud_cli::dev::session::Session;
use common::{TestResult, Workshop};
use running::{Developing, signed_in};
use serde_json::Value;

const CONTENT: &str = "A plan that was made up for this test.";

fn page(session: &mut Session, path: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let (status, html) = session.open(path)?;
    assert_eq!(status, 200, "{html}");
    let (_, rest) = html
        .split_once("type=\"application/json\">")
        .ok_or("the page has no data")?;
    let (data, _) = rest.split_once("</script>").ok_or("the data has no end")?;
    Ok(serde_json::from_str(data)?)
}

fn upload(session: &mut Session) -> Result<String, Box<dyn std::error::Error>> {
    let headers = [("Content-Type", "text/plain")];
    let path = "/apps/papers/uploads?name=plan.txt";
    let (status, answer) = session.send_bytes(path, &headers, CONTENT.as_bytes())?;
    assert_eq!(status, 200, "{answer}");
    let uploaded: Value = serde_json::from_str(&answer)?;
    Ok(uploaded["id"].as_str().ok_or("no id")?.to_owned())
}

fn attach(session: &mut Session, file: &str) -> TestResult {
    let headers = [
        ("Content-Type", "application/json"),
        ("X-Inertia", "true"),
        ("X-Plugin-Files", file),
    ];
    let body = br#"{"title":"Plan"}"#;
    let (status, answer) = session.send_bytes("/apps/papers", &headers, body)?;
    assert!((200..400).contains(&status), "{status} {answer}");
    Ok(())
}

#[test]
#[ignore = "needs ACLOUD_TEST_SERVER_BINARY, _HOME and an empty _DATABASE"]
fn a_new_plugin_with_files_shows_its_page_and_takes_a_file() -> TestResult {
    let workshop = Workshop::new("page")?;
    workshop.succeed("", &["new", "papers", "--files"]);
    workshop.succeed("papers", &["test"]);
    workshop.succeed("papers", &["build"]);
    let program = std::env::var("ACLOUD_TEST_SERVER_BINARY")?;

    let developing = Developing::start(&workshop, "papers", &["dev", "--binary", &program])?;
    developing.until("Running after")?;
    let password = std::fs::read_to_string(workshop.config().join("dev/papers/password"))?;
    let mut session = signed_in(&password)?;

    let empty = page(&mut session, "/apps/papers")?;
    assert_eq!(empty["component"], "plugins/View", "{empty}");
    assert_eq!(empty["props"]["view"], "Documents", "{empty}");

    let file = upload(&mut session)?;
    attach(&mut session, &file)?;
    let filled = page(&mut session, "/apps/papers")?;
    let listed = &filled["props"]["data"]["documents"][0];
    assert_eq!(listed["title"], "Plan", "{filled}");
    let opened = format!("/apps/papers/{}", listed["id"]);
    let details = page(&mut session, &opened)?;
    let link = details["props"]["files"][&file].as_str().ok_or("no link")?;
    let (status, content) = session.open(link)?;
    assert_eq!((status, content.as_str()), (200, CONTENT), "{link}");

    developing.interrupt()
}
