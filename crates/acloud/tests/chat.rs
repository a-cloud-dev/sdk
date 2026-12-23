#![cfg(feature = "testing")]

use std::path::{Path, PathBuf};

use acloud::calls;
use acloud::chat::{self, Mark, Message, NewRoom, Position};
use acloud::prelude::*;
use acloud::testing::TestApp;

const ME: &str = "1";

fn app() -> Result<TestApp> {
    let folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app");
    TestApp::start(folder)
}

fn status<T>(outcome: Result<T>) -> Option<u16> {
    outcome.err().map(|error| error.kind().status())
}

#[test]
fn a_person_reads_answers_and_reacts() -> Result<()> {
    let mut app = app()?;
    let room = app.stand_ins().chat.add_room("Harbour", &[ME, "2"]);
    let asked = app.stand_ins().chat.say(&room, "2", "Cranes on Friday?");

    let unread = app.run(|| Ok(chat::rooms(None, 10)?.items[0].unread))?;
    assert_eq!(unread, 1);

    let token = app.run(|| Ok(chat::changes(None)?.token))?;
    let answer = || {
        let yes = Message::text(&room, "Yes.", "answer").reply_to(&asked);
        chat::send(&[yes])
    };
    let first = app.run(answer)?;
    assert_eq!(app.run(answer)?, first);

    let (texts, unread, changed) = app.run(|| {
        chat::react(&room, &asked, "+1", "thumb")?;
        chat::mark_read(&[Mark {
            room: room.clone(),
            event: asked.clone(),
        }])?;
        let timeline = chat::read(&room, None, &Position::Newest, 50)?;
        let texts: Vec<String> = timeline
            .events
            .iter()
            .map(|one| one.text().to_owned())
            .collect();
        assert_eq!(timeline.events[0].reactions[0].people, [ME]);
        let unread = chat::summaries(std::slice::from_ref(&room))?[0].unread;
        Ok((texts, unread, chat::changes(Some(&token))?.rooms.len()))
    })?;

    assert_eq!(texts, ["Cranes on Friday?", "Yes."]);
    assert_eq!((unread, changed), (0, 1));
    Ok(())
}

#[test]
fn rooms_are_made_once_and_guarded_as_on_the_server() -> Result<()> {
    let mut app = app()?;
    let locked = app.stand_ins().chat.add_room("Locked", &[ME]);
    app.stand_ins().chat.encrypt(&locked);
    let theirs = app.stand_ins().chat.add_room("Theirs", &["2", ME]);
    let hidden = app.stand_ins().chat.add_room("Hidden", &["2"]);

    let refused = app.run(|| {
        let wanted = NewRoom {
            name: "Plans".into(),
            people: vec!["2".into()],
            key: "plans".into(),
            ..NewRoom::default()
        };
        assert_eq!(chat::create(&wanted)?, chat::create(&wanted)?);
        let encrypted = chat::say(&locked, "hello", "a");
        let outside = chat::read(&hidden, None, &Position::Newest, 10);
        let not_mine = chat::set_role(&theirs, "2", chat::Role::Member);
        let empty = chat::say(&theirs, " ", "b");
        Ok([
            status(encrypted),
            status(outside),
            status(not_mine),
            status(empty),
        ])
    })?;

    assert_eq!(refused, [Some(409), Some(404), Some(403), Some(422)]);
    Ok(())
}

#[test]
fn a_call_shows_who_is_in_it() -> Result<()> {
    let mut app = app()?;
    let room = app.stand_ins().chat.add_room("Harbour", &[ME, "2"]);
    app.stand_ins().chat.start_call(&room, "2");

    let people = app.run(|| {
        let ticket = calls::join(&room)?;
        assert!(!ticket.id.is_empty() && calls::available()?);
        let going = calls::active(std::slice::from_ref(&room))?;
        calls::leave(&room)?;
        Ok(going[0].participants.len())
    })?;

    assert_eq!(people, 2);
    Ok(())
}
