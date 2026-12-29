#![cfg(feature = "testing")]
//! Connections to other servers and names on the internet.

use std::path::Path;
use std::time::Duration;

use acloud::secrets::{self, Reach};
use acloud::testing::{Certificate, Client, TestApp};
use acloud::{ErrorKind, Result};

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

const MAILBOX: Reach<'static> = Reach {
    name: "mailbox",
    server: "imap.example.org",
    port: 993,
};
const PLAIN: &str = "AGFubmEAc2VjcmV0LXdvcmQ=";

#[test]
fn a_key_signs_in_without_the_plugin_seeing_it() -> Result<()> {
    let (mut app, mut client) = app()?;
    app.run(|| secrets::set_mine("mailbox:7", "secret-word", &MAILBOX))?;
    let mut far = app.server("imap.example.org", 993, Certificate::Valid);

    client.send("fetch verified mailbox:7 a1_CAPABILITY a2_AUTHENTICATE_PLAIN\n")?;
    let mut visitor = far.visitor()?;
    visitor.send("* OK ready\r\n")?;
    assert_eq!(visitor.line()?, "a1 CAPABILITY");
    visitor.send("a1 OK\r\n")?;
    assert_eq!(visitor.line()?, "a2 AUTHENTICATE PLAIN");
    visitor.send("+\r\n")?;
    assert_eq!(visitor.line()?, PLAIN);
    visitor.send("a2 OK\r\n")?;
    assert_eq!(client.line()?, "a2 OK, again false");

    client.send("fetch verified mailbox:7 AUTH_LOGIN YW5uYQ==\n")?;
    let mut visitor = far.visitor()?;
    visitor.send("220 mx\r\n")?;
    for asked in ["AUTH LOGIN", "YW5uYQ=="] {
        assert_eq!(visitor.line()?, asked);
        visitor.send("334 VXNlcm5hbWU6\r\n")?;
    }
    assert_eq!(visitor.line()?, "c2VjcmV0LXdvcmQ=");
    Ok(())
}

#[test]
fn a_key_stays_where_it_was_not_set_for_or_nobody_asked() -> Result<()> {
    let (mut app, mut client) = app()?;
    let elsewhere = Reach {
        server: "smtp.example.org",
        ..MAILBOX
    };
    app.run(|| secrets::set_mine("mailbox:7", "secret-word", &MAILBOX))?;
    app.run(|| secrets::set_mine("mailbox:8", "secret-word", &elsewhere))?;
    let mut far = app.server("imap.example.org", 993, Certificate::Valid);
    let not_asked = "Invalid: a key is sent once";
    let not_set = "NotFound: no key with this name is set for this server";

    let too_long = "Invalid: a user name";

    for (line, answer, expected) in [
        ("verified mailbox:0 a1_AUTHENTICATE_PLAIN", "+", too_long),
        ("any mailbox:7 a1_AUTHENTICATE_PLAIN", "+", not_asked),
        (
            "verified mailbox:7 a1_AUTHENTICATE_PLAIN",
            "a1 NO",
            not_asked,
        ),
        ("verified mailbox:7 MAIL_FROM:<", "334", not_asked),
        ("verified mailbox:7 a1_AUTHENTICATE_LOGIN", "+", not_asked),
        ("verified mailbox:8 a1_AUTHENTICATE_PLAIN", "+", not_set),
        ("verified mailbox:9 a1_AUTHENTICATE_PLAIN", "+", not_set),
    ] {
        client.send(format!("fetch {line}\n"))?;
        let mut visitor = far.visitor()?;
        visitor.send("* OK ready\r\n")?;
        visitor.line()?;
        visitor.send(format!("{answer}\r\n"))?;

        let told = client.line()?;
        assert!(told.starts_with(expected), "{line}: {told}");
        assert!(visitor.received()?.is_empty(), "{line}");
    }
    Ok(())
}

#[test]
fn a_refusal_and_a_lost_server_are_two_answers() -> Result<()> {
    let (mut app, mut client) = app()?;
    let mut far = app.server("imap.example.org", 993, Certificate::Valid);

    for (key, answer, expected) in [
        (
            "secret-word",
            Some("a1 NO wrong password"),
            "a1 NO wrong password, again false",
        ),
        (
            "secret-word",
            Some("a1 NO no secret-word"),
            "a1 NO no secret-word, again false",
        ),
        ("secret-word", None, "gone, again false"),
    ] {
        app.run(|| secrets::set_mine("mailbox:7", key, &MAILBOX))?;
        client.send("fetch verified mailbox:7 a1_AUTHENTICATE_PLAIN\n")?;
        let mut visitor = far.visitor()?;
        visitor.send("* OK ready\r\n")?;
        visitor.line()?;
        visitor.send("+\r\n")?;
        visitor.line()?;
        match answer {
            Some(answer) => visitor.send(format!("{answer}\r\n"))?,
            None => visitor.leave()?,
        }
        assert_eq!(client.line()?, expected, "{answer:?}");
    }
    Ok(())
}

#[test]
fn a_question_of_an_earlier_command_gets_no_key() -> Result<()> {
    let (mut app, mut client) = app()?;
    app.run(|| secrets::set_mine("mailbox:7", "secret-word", &MAILBOX))?;
    let mut far = app.server("imap.example.org", 993, Certificate::Valid);

    client.send("hurry\n")?;
    let mut visitor = far.visitor()?;
    for answer in ["220 mx\r\n", "334 \r\n"] {
        assert_eq!(visitor.line()?, "AUTH PLAIN");
        visitor.send(answer)?;
    }

    let told = client.line()?;
    assert!(told.starts_with("Invalid: a key is sent once"), "{told}");
    Ok(())
}

#[test]
fn a_connection_that_asked_for_wrong_keys_gets_none_any_more() -> Result<()> {
    let (mut app, mut client) = app()?;
    app.run(|| secrets::set_mine("mailbox:7", "secret-word", &MAILBOX))?;
    let mut far = app.server("imap.example.org", 993, Certificate::Valid);

    client.send("guess\n")?;
    let mut visitor = far.visitor()?;
    visitor.send("220 mx\r\n")?;
    assert_eq!(visitor.line()?, "AUTH PLAIN");
    visitor.send("334 \r\n")?;

    let told = client.line()?;
    assert!(told.starts_with("Invalid: a key is sent once"), "{told}");
    Ok(())
}

#[test]
fn a_key_is_replaced_and_removed_only_by_its_owner() -> Result<()> {
    let (mut app, _client) = app()?;
    app.sign_in("a", "Anna");
    app.run(|| secrets::set_mine("mailbox:7", "of anna", &MAILBOX))?;
    app.run(|| secrets::set_mine("mailbox:7", "again of anna", &MAILBOX))?;
    app.run(|| secrets::set_for("robot", "of the plugin", &MAILBOX))?;

    let by_the_plugin = app.run(|| secrets::set_for("mailbox:7", "value", &MAILBOX));
    app.sign_in("b", "Ben");
    let by_another = app.run(|| secrets::set_mine("mailbox:7", "value", &MAILBOX));
    let of_the_plugin = app.run(|| secrets::set_mine("robot", "value", &MAILBOX));
    let removed = app.run(|| secrets::remove("mailbox:7"));

    for refused in [by_the_plugin, by_another, of_the_plugin, removed] {
        let kind = refused.err().map(|error| error.kind());
        assert_eq!(kind, Some(ErrorKind::Conflict));
    }
    app.sign_in("a", "Anna");
    app.run(|| secrets::remove("mailbox:7"))?;
    app.sign_in("b", "Ben");
    app.run(|| secrets::set_mine("mailbox:7", "of ben", &MAILBOX))
}

#[acloud::jobs]
mod tidying {
    use acloud::prelude::*;
    use acloud::secrets;

    #[job]
    fn forget(name: String) -> Result<()> {
        secrets::remove(&name)
    }

    #[job]
    fn take_over(name: String) -> Result<()> {
        secrets::set_for(&name, "of the job", &super::MAILBOX)
    }

    #[job]
    fn swap(name: String) -> Result<()> {
        acloud::db::attempt(|| {
            secrets::remove(&name)?;
            secrets::set_for(&name, "of the job", &super::MAILBOX)
        })
    }
}

#[test]
fn a_job_removes_the_key_of_a_person_and_never_replaces_it() -> Result<()> {
    let (mut app, _client) = app()?;
    app.run(|| secrets::set_mine("mailbox:7", "of anna", &MAILBOX))?;

    for job in ["take_over", "swap"] {
        let refused = app.run_job(job, "\"mailbox:7\"");
        let told = refused.err().map(|error| format!("{error:?}"));
        let told = told.unwrap_or_default();
        assert!(told.contains("changed by someone else"), "{job} {told}");
        assert!(app.run(|| secrets::is_set("mailbox:7"))?);
    }
    app.run_job("forget", "\"mailbox:7\"")?;

    assert!(!app.run(|| secrets::is_set("mailbox:7"))?);
    Ok(())
}

#[test]
fn a_key_is_kept_only_for_a_server_the_plugin_names() -> Result<()> {
    let (mut app, _client) = app()?;
    for refused in [
        Reach {
            port: 25,
            ..MAILBOX
        },
        Reach {
            name: "other",
            ..MAILBOX
        },
        Reach {
            name: "inside",
            port: 7503,
            server: "mx.example.net",
        },
        Reach {
            server: "192.0.2.1",
            ..MAILBOX
        },
    ] {
        let kept = app.run(|| secrets::set_for("robot", "value", &refused));
        assert_eq!(
            kept.err().map(|error| error.kind()),
            Some(ErrorKind::Invalid)
        );
    }
    app.run(|| secrets::set_for("robot", "value", &MAILBOX))?;
    assert!(app.run(|| secrets::is_set("robot"))?);
    Ok(())
}

#[test]
fn one_person_keeps_20_keys_and_leaves_room_for_the_others() -> Result<()> {
    let (mut app, _client) = app()?;
    app.run(|| {
        (0..20).try_for_each(|n| secrets::set_mine(&format!("mailbox:{n}"), "value", &MAILBOX))
    })?;

    let more = app.run(|| secrets::set_mine("mailbox:20", "value", &MAILBOX));
    app.run(|| secrets::set_mine("mailbox:1", "other", &MAILBOX))?;
    app.run(|| secrets::set_for("robot", "value", &MAILBOX))?;

    assert_eq!(more.err().map(|error| error.kind()), Some(ErrorKind::Limit));
    Ok(())
}
