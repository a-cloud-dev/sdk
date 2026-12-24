#![cfg(feature = "testing")]
//! What a connection can do beside reading lines, and what it cannot.

use std::path::Path;
use std::time::Duration;

use acloud::prelude::*;
use acloud::testing::{Client, TestApp};

#[derive(Table)]
pub struct Note {
    pub id: Id,
    pub owner: String,
    pub text: String,
}

#[acloud::service]
mod desk {
    use std::time::Duration;

    use acloud::prelude::*;
    use acloud::service::{Connection, Heard};

    use super::{NewNote, Note};

    #[step]
    fn add(text: String, mut times: i64) -> Result<i64> {
        while times > 0 {
            let owner = me()?.id;
            let text = text.clone();
            Note::insert(NewNote { owner, text })?;
            times -= 1;
        }
        if text == "forbidden" {
            return Err(Error::invalid("not this word"));
        }
        Note::query().count()
    }

    #[step]
    fn nothing() -> Result<()> {
        Ok(())
    }

    #[port(7600, secure_later)]
    async fn front_desk(mut client: Connection) -> Result<()> {
        while let Some(line) = client.line_up_to(40).await? {
            let (word, rest) = line.split_once(' ').unwrap_or((&line, ""));
            match word {
                "secure" => client.secure("go\n").await?,
                "login" => {
                    let answer = match client.sign_in(rest, "right").await {
                        Ok(person) => format!("you are {}\n", person.id()),
                        Err(error) => format!("{error}\n"),
                    };
                    client.send(answer).await?;
                }
                "add" => {
                    let answer = match add(rest.to_owned(), 2).await {
                        Ok(count) => format!("{count}\n"),
                        Err(error) => format!("{error}\n"),
                    };
                    client.send(answer).await?;
                }
                "bytes" => {
                    let count = rest.parse().unwrap_or(0);
                    let Some(bytes) = client.bytes(count).await? else {
                        return Ok(());
                    };
                    client.send(format!("{}\n", bytes.len())).await?;
                }
                "large" => client.send(vec![b'x'; 100_000]).await?,
                "short" => {
                    let next = client.line().within(Duration::from_secs(5)).await;
                    let answer = next.map_or_else(|error| error.to_string(), |_| "ok".into());
                    client.send(format!("{answer}\n")).await?;
                }
                "mistake" => {
                    let kept = Note::query().count();
                    client.send(format!("{}\n", kept.is_err())).await?;
                }
                "fail" => return Err(Error::internal("told to fail")),
                "peer" => {
                    client
                        .send(format!("{}\n", client.peer().to_owned()))
                        .await?
                }
                _ => nothing().await?,
            }
        }
        Ok(())
    }

    #[port(7601, plain)]
    async fn bell(mut client: Connection) -> Result<()> {
        client.listen("door")?;
        while let Some(heard) = client.next().await? {
            let answer = match heard {
                Heard::Line(line) => format!("{line}!\n"),
                Heard::Told(text) => format!("told {text}\n"),
                Heard::Missed => "missed\n".to_owned(),
                _ => continue,
            };
            client.send(answer).await?;
        }
        client.send("nobody reads this\n").await
    }
}

fn app() -> Result<TestApp> {
    let mut app = TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/notes"))?;
    app.app_password("7", "ada", "right");
    Ok(app)
}

fn ask(client: &mut Client, line: &str) -> Result<String> {
    client.send(format!("{line}\n"))?;
    client.line()
}

#[test]
fn what_was_sent_before_the_encryption_is_never_read_after_it() -> Result<()> {
    let mut client = app()?.connect(7600)?;

    client.send("secure\npeer\n")?;
    assert_eq!(client.received()?, b"go\n");

    assert_eq!(ask(&mut client, "login ada")?, "you are 7");
    Ok(())
}

#[test]
fn nobody_signs_in_without_encryption() -> Result<()> {
    let mut client = app()?.connect(7600)?;
    assert_eq!(ask(&mut client, "login ada")?, "not allowed");
    Ok(())
}

#[test]
fn a_step_that_fails_keeps_nothing_and_the_connection_goes_on() -> Result<()> {
    let mut app = app()?;
    let mut client = app.connect(7600)?;

    assert_eq!(ask(&mut client, "add good")?, "2", "{:?}", app.log());
    assert_eq!(ask(&mut client, "add forbidden")?, "not this word");
    assert_eq!(ask(&mut client, "add good")?, "4");
    Ok(())
}

#[test]
fn a_line_that_is_too_long_is_an_error_and_its_rest_is_no_command() -> Result<()> {
    let mut app = app()?;
    let mut client = app.connect(7600)?;

    client.send(format!("{}\nadd smuggled\n", "x".repeat(100)))?;

    assert!(client.is_closed());
    assert!(client.received()?.is_empty());
    assert!(app.log().iter().any(|line| line.contains("longer than 40")));
    Ok(())
}

#[test]
fn bytes_are_counted_and_the_next_line_begins_after_them() -> Result<()> {
    let mut client = app()?.connect(7600)?;

    client.send("bytes 5\na\nb")?;
    assert!(client.line().is_err());
    client.send("\ncpeer\n")?;

    assert_eq!(
        (client.line()?, client.line()?),
        ("5".into(), "192.0.2.1".into())
    );
    client.send("large\n")?;
    assert_eq!(client.received()?.len(), 100_000);
    Ok(())
}

#[test]
fn a_wait_ends_when_its_time_is_up() -> Result<()> {
    let mut app = app()?;
    let mut client = app.connect(7600)?;

    client.send("short\n")?;
    app.let_pass(Duration::from_secs(4))?;
    assert!(client.line().is_err());
    app.let_pass(Duration::from_secs(1))?;

    assert_eq!(client.line()?, "this took too long");
    assert_eq!(ask(&mut client, "peer")?, "192.0.2.1");
    Ok(())
}

#[test]
fn a_connection_has_no_database_and_a_failure_is_in_the_log() -> Result<()> {
    let mut app = app()?;
    let mut client = app.connect(7600)?;
    let mut other = app.connect(7600)?;

    assert_eq!(ask(&mut client, "mistake")?, "true");
    client.send("fail\n")?;

    assert!(client.is_closed());
    assert!(app.log().iter().any(|line| line.contains("told to fail")));
    assert_eq!(ask(&mut other, "peer")?, "192.0.2.1");
    Ok(())
}

#[test]
fn a_client_that_leaves_is_no_failure() -> Result<()> {
    let mut app = app()?;
    let mut client = app.connect(7601)?;
    assert_eq!(ask(&mut client, "ding")?, "ding!");

    client.leave()?;

    assert!(app.log().is_empty(), "{:?}", app.log());
    assert!(app.connect(1).is_err());
    Ok(())
}

#[test]
fn a_server_that_stops_lets_a_connection_finish_what_it_began() -> Result<()> {
    let mut app = app()?;
    let mut idle = app.connect(7600)?;
    let mut busy = app.connect(7600)?;
    busy.send("bytes 5\nab")?;

    idle.server_stops()?;
    busy.server_stops()?;

    assert!(idle.is_closed());
    assert!(!busy.is_closed());
    busy.send("cde")?;
    assert_eq!(busy.line()?, "5");
    assert!(busy.is_closed());
    Ok(())
}

#[post("/ring/{who}")]
fn ring(who: String) -> Result<()> {
    desk::tell("door", &who)?;
    if who == "nobody" {
        return Err(Error::invalid("nobody rings"));
    }
    Ok(())
}

#[test]
fn a_request_tells_the_connections_that_listen_once_it_succeeded() -> Result<()> {
    let mut app = app()?;
    let mut bell = app.connect(7601)?;
    let mut other = app.connect(7600)?;

    assert_eq!(app.post("/ring/nobody", &()).status, 422);
    assert_eq!(app.post("/ring/ada", &()).status, 204);

    assert_eq!(bell.received()?, b"told ada\n");
    assert_eq!(other.received()?, b"");
    app.news_were_missed()?;
    assert_eq!(bell.received()?, b"missed\n");
    Ok(())
}

#[test]
fn news_have_the_limits_of_the_server() -> Result<()> {
    let mut app = app()?;

    let long = app.run(|| desk::tell("door", "x".repeat(4097)));
    assert!(long.is_err());
    app.run(|| desk::tell("door", "x".repeat(4096)))
}
