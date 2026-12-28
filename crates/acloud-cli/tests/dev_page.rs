//! A new plugin with files, from an empty folder to its page in a real a.cloud:
//! a file is uploaded, sent with the form and read back through its link.

mod common;
mod running;

use acloud_cli::dev::session::Session;
use common::{TestResult, Workshop};
use running::{Developing, program, signed_in};
use serde_json::Value;

const LANGUAGE: &str = "acloud.locale";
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

/// Says everything in German too, the name in other words.
fn say_it_in_german(workshop: &Workshop) -> TestResult {
    let path = workshop.root.join("papers/listing.toml");
    let english = std::fs::read_to_string(&path)?;
    let lines = english
        .lines()
        .map(|line| match line.strip_prefix("en = ") {
            Some("\"Papers\"") => format!("{line}\nde = \"Papiere\"\n"),
            Some(text) => format!("{line}\nde = {text}\n"),
            None => format!("{line}\n"),
        });
    Ok(std::fs::write(&path, lines.collect::<String>())?)
}

fn the_bar_shows_the_name_of_the_listing(session: &mut Session) -> TestResult {
    for (language, name) in [("de", "Papiere"), ("en", "Papers")] {
        let chosen = session.cookies.insert(LANGUAGE.into(), language.into());
        let shown = page(session, "/apps/papers")?;
        assert_eq!(shown["props"]["plugin"]["name"], name, "{chosen:?} {shown}");
    }
    Ok(())
}

#[test]
#[ignore = "needs a.cloud: its program in ACLOUD_BINARY or a built checkout in ACLOUD_SOURCE"]
fn a_new_plugin_with_files_shows_its_page_and_takes_a_file() -> TestResult {
    let workshop = Workshop::new("page")?;
    workshop.succeed("", &["new", "papers", "--files"]);
    say_it_in_german(&workshop)?;
    workshop.succeed("papers", &["test"]);
    workshop.succeed("papers", &["build"]);
    let program = program()?;

    let developing = Developing::start(&workshop, "papers", &["dev", "--binary", &program])?;
    developing.until("Running after")?;
    let password = std::fs::read_to_string(workshop.config().join("dev/papers/password"))?;
    let mut session = signed_in(&password)?;

    let empty = page(&mut session, "/apps/papers")?;
    assert_eq!(empty["component"], "plugins/View", "{empty}");
    assert_eq!(empty["props"]["view"], "Documents", "{empty}");

    the_bar_shows_the_name_of_the_listing(&mut session)?;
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
