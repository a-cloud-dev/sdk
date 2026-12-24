#![cfg(feature = "testing")]
//! Connections to other servers and names on the internet.

use std::path::Path;
use std::time::Duration;

use acloud::Result;
use acloud::testing::{Certificate, Client, TestApp};

#[path = "courier/plugin.rs"]
mod plugin;

fn app() -> Result<(TestApp, Client)> {
    let mut app = TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/courier"))?;
    let mut client = app.connect(7502)?;
    assert_eq!(client.line()?, "what");
    Ok((app, client))
}

fn ask(client: &mut Client, line: &str) -> Result<String> {
    client.send(format!("{line}\n"))?;
    client.line()
}

#[test]
fn a_letter_goes_encrypted_to_the_server_of_a_domain() -> Result<()> {
    let (mut app, mut client) = app()?;
    let servers = [(20, "second.example.org"), (10, "mx.example.org")];
    app.stand_ins().names.mx("example.org", &servers);
    let mut far = app.server("mx.example.org", 7503, Certificate::Unknown);

    client.send("carry example.org any\n")?;
    let mut visitor = far.visitor()?;
    visitor.send("welcome\n")?;
    assert_eq!(visitor.line()?, "secure");
    visitor.send("go\nsmuggled\n")?;
    assert!(visitor.is_encrypted());
    assert_eq!(visitor.line()?, "hello");
    visitor.send("fine\n")?;

    assert_eq!(client.line()?, "welcome 192.0.2.25 fine");
    assert!(visitor.is_closed());
    Ok(())
}

#[test]
fn a_certificate_that_nobody_vouches_for_ends_a_verified_connection() -> Result<()> {
    let (mut app, mut client) = app()?;
    app.stand_ins()
        .names
        .mx("example.org", &[(10, "mx.example.org")]);
    let mut far = app.server("mx.example.org", 7503, Certificate::Unknown);

    client.send("carry example.org verified\n")?;
    let mut visitor = far.visitor()?;
    visitor.send("welcome\n")?;
    visitor.send("go\n")?;

    assert!(visitor.is_closed());
    assert_eq!(client.line()?, "Unavailable: the connection has ended");
    Ok(())
}

#[test]
fn no_record_and_a_failed_lookup_are_two_answers() -> Result<()> {
    let (mut app, mut client) = app()?;
    assert_eq!(ask(&mut client, "carry example.org any")?, "no servers");

    app.stand_ins().names.set_broken("example.org", true);
    let answer = ask(&mut client, "carry example.org any")?;
    assert_eq!(answer, "Unavailable: no name server answers");

    app.stand_ins().names.set_broken("example.org", false);
    app.stand_ins().names.takes_no_mail("Example.org.");
    assert_eq!(ask(&mut client, "carry example.org any")?, "wants no mail");

    let found = ["198.51.100.7"];
    app.stand_ins().names.addresses("example.org", &found);
    assert_eq!(
        ask(&mut client, "names example.org")?,
        "198.51.100.7 for 300"
    );
    Ok(())
}

#[test]
fn a_server_that_is_gone_or_not_named_is_not_reached() -> Result<()> {
    let (mut app, mut client) = app()?;
    let _far = app.server("other.example.org", 7503, Certificate::Valid);

    let answer = ask(&mut client, "to delivery nobody.example.org 7503")?;
    assert_eq!(answer, "Unavailable: nothing answers there");
    for wrong in [
        "to other other.example.org 7503",
        "to delivery other.example.org 7504",
        "to inside other.example.net 7503",
    ] {
        assert!(ask(&mut client, wrong)?.starts_with("Denied"), "{wrong}");
    }
    let near = "to inside other.example.org 7503";
    assert_eq!(ask(&mut client, near)?, "at 192.0.2.25");
    app.let_pass(Duration::from_secs(1))
}
