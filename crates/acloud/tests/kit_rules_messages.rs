#![cfg(feature = "testing")]
//! What the server refuses of mail and chat, a local test refuses too.

use std::path::Path;

use acloud::blobs;
use acloud::chat::{self, Message, NewRoom, Settings};
use acloud::mail::Draft;
use acloud::prelude::*;
use acloud::testing::TestApp;

const ME: &str = "1";
const MIB: usize = 1024 * 1024;

fn app() -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))
}

fn status<T>(outcome: Result<T>) -> Option<u16> {
    outcome.err().map(|error| error.kind().status())
}

fn draft() -> Draft {
    Draft::from("1@example.org").to("robin@example.org")
}

#[test]
fn a_mail_has_a_hundred_recipients_and_a_short_subject_and_text() -> Result<()> {
    let mut app = app()?;
    let mut saved = |key: &str, mail: Draft| status(app.run(|| mail.save(key, None)));
    let crowd = (0..100).fold(draft(), |mail, number| {
        mail.copy_to(format!("{number}@example.org"))
    });

    let many = saved("a", crowd);
    let subject = saved("b", draft().subject("s".repeat(999)));
    let text = saved("c", draft().text("t".repeat(MIB + 1)));
    let fits = saved("d", draft().subject("s".repeat(998)));

    assert_eq!([many, subject, text], [Some(429); 3]);
    assert_eq!(fits, None);
    Ok(())
}

#[test]
fn a_room_has_a_short_name_and_a_small_picture() -> Result<()> {
    let mut app = app()?;
    let room = app.stand_ins().chat.add_room("Harbour", &[ME, "2"]);
    let avatar = |name: &str, media_type: &str, size: usize| -> Result<()> {
        let picture = blobs::store(name, media_type, &vec![0; size])?;
        let changes = Settings {
            avatar: Some(picture.id),
            ..Settings::default()
        };
        chat::set_room(&room, &changes)
    };

    let named = app.run(|| {
        chat::create(&NewRoom {
            name: "n".repeat(201),
            people: vec!["2".to_owned()],
            key: "k".to_owned(),
            ..NewRoom::default()
        })
    });
    let large = app.run(|| avatar("a.png", "image/png", 5 * MIB + 1));
    let text = app.run(|| avatar("a.txt", "text/plain", 1));
    let fits = app.run(|| avatar("a.png", "image/png", 1));

    assert_eq!(status(named), Some(422));
    assert_eq!(status(large), Some(429));
    assert_eq!(status(text), Some(422));
    assert_eq!(status(fits), None);
    Ok(())
}

#[test]
fn a_file_of_a_message_may_be_larger_than_20_mib() -> Result<()> {
    let mut app = app()?;
    let room = app.stand_ins().chat.add_room("Harbour", &[ME]);

    let sent = app.run(|| {
        let file = blobs::store("a.bin", "application/octet-stream", &vec![0; 20 * MIB + 1])?;
        chat::send(&[Message::file(&room, &file, "", "k")])
    });

    assert_eq!(status(sent), None);
    Ok(())
}
