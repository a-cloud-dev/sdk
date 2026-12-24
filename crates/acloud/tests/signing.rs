#![cfg(feature = "testing")]
//! A signing key leaves the plugin only as a signature, as the server allows.

use std::path::Path;

use acloud::prelude::*;
use acloud::testing::TestApp;
use acloud::{Timestamp, fetch, secrets};
use serde::Serialize;

const ENTERED: &str = "tracker.example.org";
const KEY: &str = "test-only-signing-key-of-32-bytes!";

#[derive(Serialize)]
struct Claims {
    exp: i64,
}

fn claims(ahead: i64) -> Claims {
    Claims {
        exp: Timestamp::now().unix_seconds() + ahead,
    }
}

fn app() -> Result<TestApp> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/signing");
    let mut app = TestApp::start(folder)?;
    app.stand_ins().server("requests", ENTERED, 443);
    app.stand_ins().answer("https://", 200, "{}");
    Ok(app)
}

fn status<T>(outcome: Result<T>) -> Option<u16> {
    outcome.err().map(|error| error.kind().status())
}

fn signed_to(host: &str, key: &str) -> Result<()> {
    let address = format!("https://{host}/rest/api");
    fetch::get(&address)
        .bearer_signed(key, &claims(60))
        .send()
        .map(drop)
}

#[derive(serde::Deserialize)]
struct Push {}

#[acloud::webhooks]
mod outside {
    use super::{Push, Result};

    #[webhook]
    fn git(_about: String, _push: Push) -> Result<()> {
        Ok(())
    }
}

#[test]
fn a_report_that_does_not_parse_is_noted_once_and_not_tried_again() -> Result<()> {
    let mut app = app()?;

    let read = app.report("git", "1", b"{}");
    let unread = app.report("git", "1", b"not json");

    assert!(read.is_ok() && unread.is_ok(), "{read:?} {unread:?}");
    let noted = app.log();
    assert_eq!(noted.len(), 1, "{noted:?}");
    assert!(noted[0].contains("webhook"), "{noted:?}");
    Ok(())
}

#[test]
fn a_key_of_an_entered_server_goes_to_that_port_only() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().server("requests", ENTERED, 8443);
    let listed = app.run(|| acloud::servers::list("requests"))?;
    let Some(server) = listed.iter().find(|server| server.port == 8443) else {
        return Err(Error::not_found());
    };
    app.run(|| secrets::set_for("token", "s3cret", server))?;

    let there = app.run(|| fetch::get(server.url("/")).bearer("token").send());
    let beside = app.run(|| {
        let address = format!("https://{ENTERED}/");
        fetch::get(&address).bearer("token").send()
    });
    let bare = app.run(|| secrets::set_for("token", "s3cret", "tracker.example.org:443"));

    assert!(there.is_ok(), "{there:?}");
    assert_eq!(status(beside), Some(403));
    assert!(bare.is_err(), "{bare:?}");
    Ok(())
}

#[test]
fn a_signing_key_signs_into_requests_to_entered_servers_only() -> Result<()> {
    let mut app = app()?;
    app.run(|| secrets::set("ticket", KEY))?;

    let entered = app.run(|| signed_to(ENTERED, "ticket"));
    let fixed = app.run(|| signed_to("api.example.org", "ticket"));
    let raw = app.run(|| {
        let address = format!("https://{ENTERED}/");
        fetch::get(&address).bearer("ticket").send().map(drop)
    });

    assert!(entered.is_ok(), "{entered:?}");
    assert_eq!(status(fixed), Some(403));
    assert_eq!(status(raw), Some(403));
    Ok(())
}

#[test]
fn a_token_is_given_only_for_a_long_signing_key_and_a_near_end() -> Result<()> {
    let mut app = app()?;
    app.run(|| secrets::set("ticket", KEY))?;
    app.run(|| secrets::set_for("token", KEY, ENTERED))?;

    let token = app.run(|| secrets::sign_jwt("ticket", &claims(60)));
    let of_a_server_key = app.run(|| secrets::sign_jwt("token", &claims(60)));
    let late = app.run(|| secrets::sign_jwt("ticket", &claims(7 * 60 * 60)));
    app.run(|| secrets::set("ticket", "short"))?;
    let short = app.run(|| secrets::sign_jwt("ticket", &claims(60)));

    assert!(token.is_ok(), "{token:?}");
    assert_eq!(status(of_a_server_key), Some(422));
    assert_eq!(status(late), Some(422));
    assert_eq!(status(short), Some(422));
    Ok(())
}

#[test]
fn each_kind_of_key_is_set_in_its_own_way() -> Result<()> {
    let mut app = app()?;

    let bound = app.run(|| secrets::set_for("ticket", KEY, ENTERED));
    let unbound = app.run(|| secrets::set("token", KEY));

    assert!(bound.is_err(), "{bound:?}");
    assert!(unbound.is_err(), "{unbound:?}");
    Ok(())
}
