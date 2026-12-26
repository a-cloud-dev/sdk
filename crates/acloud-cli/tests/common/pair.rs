//! The same small plugin twice: with the SDK and with bindings written by hand.

use super::{TestResult, Workshop};

const PLAIN: &str = include_str!("../guests/plain.rs");
const HANDWRITTEN: &str = include_str!("../guests/handwritten.rs");

const DEPENDENCIES: &str = "[dependencies]\n\
    wit-bindgen = \"=0.57.1\"\n\
    serde = { version = \"1\", features = [\"derive\"] }\n\
    serde_json = \"1\"\n\
    serde_urlencoded = \"0.7\"\n\n";

pub fn build_both(workshop: &Workshop) -> TestResult {
    let plain = workshop.plugin("plain", PLAIN)?;
    workshop.succeed("plain", &["migrate"]);
    workshop.succeed("plain", &["package"]);
    drop(plain);

    let hand = workshop.plugin("handwritten", "")?;
    let sdk = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    std::fs::write(hand.join("src/lib.rs"), HANDWRITTEN.replace("SDK", sdk))?;
    let manifest = workshop.file("handwritten/Cargo.toml")?;
    let (head, tail) = manifest
        .split_once("[dependencies]")
        .ok_or("no dependencies")?;
    let profile = tail.split_once("[profile.release]").ok_or("no profile")?.1;
    let manifest = format!("{head}{DEPENDENCIES}[profile.release]{profile}");
    std::fs::write(hand.join("Cargo.toml"), manifest)?;
    workshop.succeed("handwritten", &["package"]);
    Ok(())
}

pub struct Case {
    pub name: &'static str,
    pub verb: &'static str,
    pub address: &'static str,
    pub body: &'static str,
    pub rows: i64,
    pub status: u16,
    /// Instructions of the SDK handler divided by those of the handwritten one.
    pub recorded: f64,
}

pub const CASES: [Case; 4] = [
    Case {
        name: "unknown path",
        verb: "GET",
        address: "/nothing",
        body: "",
        rows: 0,
        status: 404,
        recorded: 0.788,
    },
    Case {
        name: "list 50 rows",
        verb: "GET",
        address: "/notes?limit=50",
        body: "",
        rows: 50,
        status: 200,
        recorded: 0.993,
    },
    Case {
        name: "show one",
        verb: "GET",
        address: "/notes/1",
        body: "",
        rows: 1,
        status: 200,
        recorded: 1.057,
    },
    Case {
        name: "create one",
        verb: "POST",
        address: "/notes",
        body: r#"{"title":"Milk","done":false}"#,
        rows: 1,
        status: 200,
        recorded: 1.025,
    },
];
