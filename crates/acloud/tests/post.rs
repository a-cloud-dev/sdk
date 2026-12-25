#![cfg(feature = "testing")]
//! The example of the guide for work that needs no connection.

use std::path::Path;

use acloud::db;
use acloud::http::Method;
use acloud::prelude::*;
use acloud::testing::{Certificate, Client, Server, TestApp};

#[path = "post/plugin.rs"]
mod plugin;

use plugin::Letter;

const MX: &str = "mx.example.org";

fn app() -> Result<(TestApp, Server)> {
    let mut app = TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/post"))?;
    app.stand_ins().names.mx("example.org", &[(10, MX)]);
    let far = app.server(MX, 25, Certificate::Valid);
    Ok((app, far))
}

fn write(app: &mut TestApp, recipient: &str) -> Result<()> {
    let response = app.post("/letters", &(recipient, "hello"));
    assert_eq!(response.status, 204, "{response:?}");
    app.run_workers()
}

fn state(app: &mut TestApp) -> Result<(String, i64)> {
    let letter = app.run(|| Letter::query().first())?;
    letter
        .map(|letter| (letter.state, letter.tries))
        .ok_or_else(Error::not_found)
}

fn take(visitor: &mut Client) -> Result<()> {
    visitor.send("welcome\n")?;
    assert_eq!(visitor.line()?, "encrypt");
    visitor.send("go\n")?;
    assert!(visitor.is_encrypted());
    assert_eq!(visitor.line()?, "to ada@example.org");
    Ok(())
}

#[test]
fn a_letter_is_delivered_as_soon_as_it_is_written() -> Result<()> {
    let (mut app, mut far) = app()?;
    write(&mut app, "ada@example.org")?;

    let mut visitor = far.visitor()?;
    take(&mut visitor)?;
    visitor.send("yes\n")?;
    assert_eq!(visitor.line()?, "hello");
    visitor.send("taken\n")?;

    assert_eq!(state(&mut app)?, ("sent".to_owned(), 1));
    assert!(far.visitor().is_err());
    Ok(())
}

#[test]
fn a_letter_waits_while_nobody_can_say_where_it_goes() -> Result<()> {
    let (mut app, _far) = app()?;
    app.stand_ins().names.set_broken("example.org", true);
    write(&mut app, "ada@example.org")?;
    assert_eq!(state(&mut app)?, ("waiting".to_owned(), 1));

    app.stand_ins().names.set_broken("example.org", false);
    app.stand_ins().names.takes_no_mail("example.org");
    due_again(&mut app)?;
    assert_eq!(state(&mut app)?, ("failed".to_owned(), 2));
    Ok(())
}

fn due_again(app: &mut TestApp) -> Result<()> {
    app.run(|| {
        db::statement(r#"UPDATE "letter" SET "due" = $1"#)
            .bind(Timestamp::now())
            .execute()
    })?;
    app.let_pass(std::time::Duration::from_secs(60))
}

#[test]
fn a_letter_of_a_server_that_stopped_is_taken_again() -> Result<()> {
    let (mut app, mut far) = app()?;
    write(&mut app, "ada@example.org")?;
    let mut visitor = far.visitor()?;
    take(&mut visitor)?;

    app.server_stops()?;
    visitor.send("yes\n")?;
    assert!(visitor.is_closed());
    assert!(visitor.received()?.is_empty());

    assert_eq!(state(&mut app)?, ("waiting".to_owned(), 1));
    Ok(())
}

#[test]
fn a_letter_waits_when_the_other_side_hangs_up() -> Result<()> {
    let (mut app, mut far) = app()?;
    write(&mut app, "ada@example.org")?;
    let mut visitor = far.visitor()?;
    take(&mut visitor)?;

    visitor.leave()?;

    assert_eq!(state(&mut app)?, ("waiting".to_owned(), 1));
    Ok(())
}

#[test]
fn a_domain_without_servers_takes_letters_at_its_address() -> Result<()> {
    let (mut app, _far) = app()?;
    app.stand_ins()
        .names
        .addresses("example.net", &["198.51.100.7"]);
    let mut home = app.server("example.net", 25, Certificate::Valid);
    write(&mut app, "ada@example.net")?;
    assert!(home.visitor().is_ok());

    let _nowhere = app.send(
        Method::Post,
        "/letters",
        br#"["ada@nowhere.test","x"]"#.to_vec(),
    );
    app.run_workers()?;
    let failed = app.run(|| {
        let states = Letter::query().filter(Letter::STATE.eq("failed"));
        states.count()
    })?;
    assert_eq!(failed, 1);
    Ok(())
}
