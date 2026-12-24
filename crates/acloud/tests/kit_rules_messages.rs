#![cfg(feature = "testing")]
//! What the server refuses of mail, a local test refuses too.

use std::path::Path;

use acloud::mail::Draft;
use acloud::prelude::*;
use acloud::testing::TestApp;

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
    let mut sent = |key: &str, mail: Draft| status(app.run(|| mail.send(key)));
    let crowd = (0..100).fold(draft(), |mail, number| {
        mail.copy_to(format!("{number}@example.org"))
    });

    let many = sent("a", crowd);
    let subject = sent("b", draft().subject("s".repeat(999)));
    let text = sent("c", draft().text("t".repeat(MIB + 1)));
    let fits = sent("d", draft().subject("s".repeat(998)));

    assert_eq!([many, subject, text], [Some(429); 3]);
    assert_eq!(fits, None);
    Ok(())
}
