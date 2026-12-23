//! An area a plugin draws itself, from its script to a real a.cloud: the server
//! gives out the frame, the script and what the script loads.

mod common;
mod drawing;
mod running;

use common::{TestResult, Workshop};
use running::{Developing, signed_in};
use serde_json::Value;

fn data(html: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let (_, rest) = html
        .split_once("type=\"application/json\">")
        .ok_or("the page has no data")?;
    let (data, _) = rest.split_once("</script>").ok_or("the data has no end")?;
    Ok(serde_json::from_str(data)?)
}

#[test]
#[ignore = "needs ACLOUD_TEST_SERVER_BINARY, _HOME and an empty _DATABASE"]
fn a_real_server_shows_the_surface_and_follows_its_changes() -> TestResult {
    let workshop = Workshop::new("surface-server")?;
    workshop.succeed("", &["new", "drawing"]);
    let folder = workshop.root.join("drawing");
    drawing::add(&folder)?;
    let program = std::env::var("ACLOUD_TEST_SERVER_BINARY")?;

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
        assert!(frame.contains("/sealed/editor.js"), "{frame}");
        for (file, part) in [
            ("editor.js", "editor.css"),
            ("editor.css", "url(./fonts/hand.woff2)"),
            ("fonts/hand.woff2", "font"),
        ] {
            let path = format!("/plugin-assets/drawing/{digest}/sealed/{file}");
            let (status, text) = session.open(&path)?;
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
