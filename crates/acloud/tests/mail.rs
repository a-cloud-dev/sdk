#![cfg(feature = "testing")]

use std::path::{Path, PathBuf};

use acloud::mail::{self, Draft, Marks, Purpose, Query, Selection, Sending, State};
use acloud::mail::{Action, Rule, RuleField};
use acloud::prelude::*;
use acloud::testing::TestApp;

const ME: &str = "1";

fn app() -> Result<TestApp> {
    let folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app");
    TestApp::start(folder)
}

fn inbox() -> Result<Vec<mail::Thread>> {
    let inbox = mail::mailbox(Purpose::Inbox)?;
    Ok(mail::threads(&Query::in_mailbox(inbox.id), None, 50)?.items)
}

fn status<T>(outcome: Result<T>) -> Option<u16> {
    outcome.err().map(|error| error.kind().status())
}

#[test]
fn a_person_reads_marks_and_moves_their_mail() -> Result<()> {
    let mut app = app()?;
    let mail = |app: &mut TestApp, subject: &str, text: &str| {
        let from = "robin@example.org";
        app.stand_ins().mail.receive(ME, from, subject, text)
    };
    mail(&mut app, "Lunch", "Friday at noon?");
    let plans = mail(&mut app, "Plans", "The harbour plan is attached.");
    app.stand_ins()
        .add_mail_attachment(ME, &plans, "plan.txt", "text/plain", b"cranes");

    let listed = app.run(inbox)?;
    let subjects: Vec<&str> = listed
        .iter()
        .map(|thread| thread.subject.as_str())
        .collect();
    assert_eq!(subjects, ["Plans", "Lunch"]);
    assert!(listed[0].has_attachments && listed[0].unread == 1);

    let (text, attached) = app.run(|| {
        let found = mail::messages(std::slice::from_ref(&plans))?;
        let file = mail::attachment(&plans, found[0].parts[0].index)?;
        Ok((found[0].text.clone(), file.name))
    })?;
    assert_eq!(
        (text.as_str(), attached.as_str()),
        ("The harbour plan is attached.", "plan.txt")
    );

    let token = app.run(|| Ok(mail::changes(None, 100)?.token))?;
    app.run(|| {
        let archive = mail::mailbox(Purpose::Archive)?;
        let lunch = Selection::thread(inbox()?[1].id.clone());
        mail::mark(&lunch, &Marks::read())?;
        mail::move_to(&lunch, &archive.id)?;
        mail::remove(&Selection::message(plans.clone()))
    })?;

    let (left, changed, unread_trash) = app.run(|| {
        let changed = mail::changes(Some(&token), 100)?;
        let trash = mail::mailbox(Purpose::Trash)?;
        Ok((inbox()?.len(), changed.threads.len(), trash.unread))
    })?;
    assert_eq!((left, changed, unread_trash), (0, 4, 1));
    Ok(())
}

#[test]
fn sending_twice_with_one_key_sends_once_and_can_be_undone_until_it_leaves() -> Result<()> {
    let mut app = app()?;
    let asked = app
        .stand_ins()
        .mail
        .receive(ME, "robin@example.org", "Lunch", "Friday?");

    let answer = || -> Result<mail::Submission> {
        let me = mail::identities()?.remove(0).address;
        Draft::from(me)
            .to("robin@example.org")
            .subject("Re: Lunch")
            .text("Yes.")
            .in_reply_to(asked.clone())
            .send_with(&Sending {
                undo_seconds: 30,
                ..Sending::key("answer-1")
            })
    };
    let first = app.run(answer)?;
    let again = app.run(answer)?;
    assert_eq!(first.id, again.id);
    assert_eq!(first.state, State::Waiting);

    let called_back = app.run(|| {
        let me = mail::identities()?.remove(0).address;
        let other = Draft::from(me).to("grace@example.org").send("other")?;
        mail::cancel(&other.id)?;
        Ok(status(mail::cancel(&other.id)))
    })?;
    assert_eq!(called_back, Some(404));

    app.stand_ins().mail.send_waiting();
    let (state, too_late, threads) = app.run(|| {
        let found = mail::submissions(std::slice::from_ref(&first.id))?;
        let sent = mail::mailbox(Purpose::Sent)?;
        let sent = mail::threads(&Query::in_mailbox(sent.id), None, 10)?;
        let asked = inbox()?.remove(0).id;
        let own = sent.items.iter().filter(|one| one.id == asked).count();
        Ok((found[0].state, status(mail::cancel(&first.id)), own))
    })?;
    assert_eq!((state, too_late, threads), (State::Sent, Some(409), 1));
    Ok(())
}

#[test]
fn the_limits_and_refusals_are_those_of_the_server() -> Result<()> {
    let mut app = app()?;

    let refused = app.run(|| {
        let me = mail::identities()?.remove(0).address;
        let nobody = Draft::from(me.clone()).send("a");
        let stranger = Draft::from("someone@example.org")
            .to("robin@example.org")
            .send("b");
        let unnamed = Draft::from(me).to("robin@example.org").send("");
        let many = mail::messages(&vec!["1".to_owned(); 21]);
        Ok([
            status(nobody),
            status(stranger),
            status(unnamed),
            status(many),
        ])
    })?;

    assert_eq!(refused, [Some(422), Some(403), Some(422), Some(429)]);
    Ok(())
}

#[test]
fn a_mail_is_drawn_and_a_formatted_answer_names_what_it_quotes() -> Result<()> {
    let mut app = app()?;
    let from = "robin@example.org";
    let found = app.stand_ins().mail.receive(ME, from, "Lunch", "Friday?");

    let drawn = app.run(|| mail::display(&found))?;
    assert_eq!(
        (drawn.message.as_str(), drawn.remote_pictures),
        (&*found, 0)
    );
    assert_eq!(status(app.run(|| mail::display("999"))), Some(404));

    let answer = Draft::from("ada@example.org")
        .to(from)
        .document(r#"{"blocks":[]}"#)
        .quoting(&found);
    assert_eq!(answer.quotes.as_deref(), Some(&*found));
    assert!(answer.document.is_some());
    Ok(())
}

#[test]
fn rules_sort_new_mail_and_drafts_replace_each_other() -> Result<()> {
    let mut app = app()?;
    app.run(|| {
        let archive = mail::mailbox(Purpose::Archive)?;
        mail::set_rules(&[Rule {
            field: RuleField::Subject,
            contains: "newsletter".into(),
            action: Action::MoveTo(archive.id),
            enabled: true,
        }])?;
        mail::set_signature("Ada")
    })?;
    app.stand_ins()
        .mail
        .receive(ME, "news@example.org", "Newsletter May", "News.");

    let (kept, signature, drafts) = app.run(|| {
        let me = mail::identities()?.remove(0).address;
        let first = Draft::from(me.clone()).subject("One").save("k1", None)?;
        assert_eq!(
            Draft::from(me.clone()).subject("One").save("k1", None)?,
            first
        );
        Draft::from(me).subject("Two").save("k2", Some(&first))?;
        let drafts = mail::mailbox(Purpose::Drafts)?;
        Ok((inbox()?.len(), mail::signature()?, drafts.total))
    })?;

    assert_eq!((kept, signature.as_str(), drafts), (0, "Ada", 1));
    Ok(())
}
