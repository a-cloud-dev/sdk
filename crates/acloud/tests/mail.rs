#![cfg(feature = "testing")]

use std::path::Path;

use acloud::blobs;
use acloud::mail::{self, Draft, Sending, State};
use acloud::prelude::*;
use acloud::testing::TestApp;

const ME: &str = "1";
const FRIEND: &str = "robin@example.org";

fn app() -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))
}

fn status<T>(outcome: Result<T>) -> Option<u16> {
    outcome.err().map(|error| error.kind().status())
}

fn letter() -> Result<Draft> {
    let me = mail::identities()?.remove(0).address;
    Ok(Draft::from(me).to(FRIEND).subject("Lunch").text("Friday?"))
}

#[test]
fn sending_twice_with_one_key_sends_once_and_can_be_undone_until_it_leaves() -> Result<()> {
    let mut app = app()?;
    let send = || {
        letter()?.send_with(&Sending {
            undo_seconds: 30,
            ..Sending::key("answer-1")
        })
    };
    let first = app.run(send)?;
    let again = app.run(send)?;
    assert_eq!(first.id, again.id);
    assert_eq!(first.state, State::Waiting);

    let called_back = app.run(|| {
        let other = letter()?.send("other")?;
        mail::cancel(&other.id)?;
        Ok(status(mail::cancel(&other.id)))
    })?;
    assert_eq!(called_back, Some(404));
    assert!(app.stand_ins().mail.sent().is_empty());

    app.stand_ins().mail.send_waiting();
    let (found, too_late) = app.run(|| {
        let found = mail::submissions(std::slice::from_ref(&first.id))?;
        Ok((found, status(mail::cancel(&first.id))))
    })?;
    assert_eq!((found[0].state, too_late), (State::Sent, Some(409)));
    assert_eq!(found[0].recipients[0].status, "delivered");
    let subjects: Vec<String> = app
        .stand_ins()
        .mail
        .sent()
        .iter()
        .map(|sent| sent.subject.clone())
        .collect();
    assert_eq!(subjects, ["Lunch"]);
    Ok(())
}

#[test]
fn a_person_sends_from_their_confirmed_address_and_sees_only_their_own() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().confirm_address(ME, "ada@example.net");

    let sent = app.run(|| {
        let me = mail::identities()?.remove(0);
        assert_eq!((me.address.as_str(), me.default), ("ada@example.net", true));
        letter()?.send("a")
    })?;
    app.sign_in("2", "Grace");
    let others = app.run(|| {
        let seen = mail::submissions(std::slice::from_ref(&sent.id))?.len();
        Ok((seen, status(mail::cancel(&sent.id))))
    })?;

    assert_eq!(others, (0, Some(404)));
    Ok(())
}

#[test]
fn the_limits_and_refusals_are_those_of_the_server() -> Result<()> {
    let mut app = app()?;

    let refused = app.run(|| {
        let me = mail::identities()?.remove(0).address;
        let nobody = Draft::from(me.clone()).send("a");
        let stranger = Draft::from("someone@example.org").to(FRIEND).send("b");
        let unnamed = letter()?.send("");
        let nowhere = Draft::from(me).to("robin").send("c");
        let shapeless = letter()?.document(r#"{"blocks":[]}"#).send("d");
        let many = mail::submissions(&vec!["1".to_owned(); 51]);
        Ok([
            status(nobody),
            status(stranger),
            status(unnamed),
            status(nowhere),
            status(shapeless),
            status(many),
        ])
    })?;

    let expected = [422, 403, 422, 422, 422, 429];
    assert_eq!(refused, expected.map(Some));
    Ok(())
}

#[test]
fn a_formatted_mail_takes_files_up_to_20_mib() -> Result<()> {
    let mut app = app()?;
    let formatted = r#"{"type":"doc","content":[]}"#;

    let (fits, large) = app.run(|| {
        let plan = blobs::store("plan.txt", "text/plain", b"cranes")?;
        let film = blobs::store("film.mp4", "video/mp4", &vec![0; 20 * 1024 * 1024])?;
        let small = letter()?.document(formatted).attach(&plan);
        let both = small.clone().attach(&film);
        Ok((status(small.send("a")), status(both.send("b"))))
    })?;

    assert_eq!((fits, large), (None, Some(429)));
    Ok(())
}

#[test]
fn a_cloud_without_a_mail_server_has_no_address_and_sends_nothing() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().mail.is_off = true;

    let (addresses, sent) = app.run(|| {
        let sent = Draft::from("1@example.org").to(FRIEND).send("a");
        Ok((mail::identities()?.len(), status(sent)))
    })?;

    assert_eq!((addresses, sent), (0, Some(503)));
    Ok(())
}
