//! An area a plugin draws itself, from its script to a real a.cloud: the server
//! gives out the frame, the script and what the script loads.

mod common;
mod drawing;
mod running;

use common::{TestResult, Workshop};
use running::{Developing, SERVER, program, signed_in};
use serde_json::Value;

fn data(html: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let (_, rest) = html
        .split_once("type=\"application/json\">")
        .ok_or("the page has no data")?;
    let (data, _) = rest.split_once("</script>").ok_or("the data has no end")?;
    Ok(serde_json::from_str(data)?)
}

/// Where the frame loads the script and everything beside it from.
fn sealed(frame: &str) -> Option<String> {
    let (_, rest) = frame.split_once("data-entry=\"")?;
    let entry = rest.split_once('"')?.0.strip_prefix(SERVER)?;
    Some(entry.strip_suffix("/editor.js")?.to_owned())
}

#[test]
#[ignore = "needs a.cloud: its program in ACLOUD_BINARY or a built checkout in ACLOUD_SOURCE"]
fn a_real_server_shows_the_surface_and_follows_its_changes() -> TestResult {
    let workshop = Workshop::new("surface-server")?;
    workshop.succeed("", &["new", "drawing"]);
    let folder = workshop.root.join("drawing");
    drawing::add(&folder)?;
    let program = program()?;

    let developing = Developing::start(&workshop, "drawing", &["dev", "--binary", &program])?;
    developing.until("Running after")?;
    let password = std::fs::read_to_string(workshop.config().join("dev/drawing/password"))?;
    let mut session = signed_in(&password)?;
    let mut digest = || -> Result<String, Box<dyn std::error::Error>> {
        let (status, html) = session.open("/apps/drawing")?;
        assert_eq!(status, 200, "{html}");
        let page = data(&html)?;
        let digest = page["props"]["plugin"]["assets"]
            .as_str()
            .ok_or("no assets")?;
        let (status, frame) = session.open(&format!("/plugin-surface/drawing/{digest}/editor"))?;
        assert_eq!(status, 200, "{frame}");
        let folder = sealed(&frame).ok_or("the frame names no script")?;
        for (file, part) in [
            ("editor.js", "editor.css"),
            ("editor.css", "url(./fonts/hand.woff2)"),
            ("fonts/hand.woff2", "font"),
        ] {
            let (status, text) = session.open(&format!("{folder}/{file}"))?;
            assert_eq!(status, 200, "{file}");
            assert!(text.contains(part), "{file}: {text}");
        }
        Ok(digest.to_owned())
    };
    let first = digest()?;

    let changed = drawing::SCRIPT.replace("sized(20)", "sized(24)");
    drawing::write(&folder, "surface/editor.ts", &changed)?;
    developing.until("Running after")?;
    assert_ne!(digest()?, first);

    developing.interrupt()
}
