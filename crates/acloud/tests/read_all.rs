#![cfg(feature = "testing")]
//! A plugin reads all files of a kind of a person who agreed, and no longer.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use acloud::events::{Delivery, platform};
use acloud::files::{self, Part, ReadingState};
use acloud::prelude::*;
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

thread_local! {
    static SEEN: RefCell<Seen> = RefCell::new(Seen::default());
}

#[derive(Clone, Default)]
struct Seen {
    cursor: Option<String>,
    changed: Vec<String>,
    gone: Vec<String>,
    ended: Vec<String>,
}

#[acloud::events]
mod reading {
    use super::*;

    #[on(platform::READS_CHANGED)]
    fn changed(delivery: Delivery) -> Result<()> {
        let person = delivery.subject.id;
        let cursor = SEEN.with_borrow(|seen| seen.cursor.clone());
        let found = files::changes(Some(&person), cursor.as_deref(), 500)?;
        SEEN.with_borrow_mut(|seen| {
            seen.changed = found.changed.into_iter().map(|entry| entry.id).collect();
            seen.gone = found.gone;
            seen.cursor = Some(found.cursor);
        });
        Ok(())
    }

    #[on(platform::READING_ENDED)]
    fn ended(delivery: Delivery) -> Result<()> {
        SEEN.with_borrow_mut(|seen| seen.ended.push(delivery.subject.id));
        Ok(())
    }
}

#[acloud::tools]
mod assistant {
    use super::*;

    #[tool(read, about = "List the PDFs the person let the app read.")]
    fn pdfs() -> Result<String> {
        names("application/pdf").map(|found| found.join(", "))
    }

    #[tool(read, about = "Look up one file by its id.")]
    fn look(id: String) -> Result<String> {
        files::get(&id).map(|entry| entry.name)
    }

    #[tool(write, about = "Plan the reminder.")]
    fn plan() -> Result<()> {
        super::work::REMIND.key("month").enqueue(&2)
    }

    #[tool(write, about = "Call the reminder off.")]
    fn forget() -> Result<()> {
        super::work::REMIND.cancel("month").map(drop)
    }

    #[tool(write, about = "Read the PDFs later.")]
    fn later() -> Result<()> {
        super::work::REMIND.key("later").enqueue(&0)
    }
}

#[acloud::jobs]
mod work {
    use super::*;

    #[job]
    fn remind(number: i64) -> Result<()> {
        if number == 0 {
            files::mine(Some("1"), Part::of("application/pdf"))?;
        }
        Ok(())
    }
}

#[acloud::webhooks]
mod outside {
    use super::*;

    #[webhook(raw)]
    fn scan(person: String, _body: Vec<u8>) -> Result<()> {
        files::mine(Some(&person), Part::of("application/pdf")).map(drop)
    }
}

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app")
}

fn heard(app: &mut TestApp) -> Result<Seen> {
    SEEN.with_borrow_mut(|seen| (seen.changed, seen.gone) = (Vec::new(), Vec::new()));
    app.deliver_file_events()?;
    Ok(SEEN.with_borrow(Clone::clone))
}

fn names(kind: &str) -> Result<Vec<String>> {
    let found = files::mine(None, Part::of(kind))?;
    Ok(found.entries.into_iter().map(|entry| entry.name).collect())
}

fn status<T>(outcome: Result<T>) -> Option<u16> {
    outcome.err().map(|error| error.kind().status())
}

#[test]
fn only_the_kind_a_person_agreed_to_is_read() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let bill = app.stand_ins().add_file(None, "bill.pdf", b"%PDF bill");
    app.stand_ins().add_file(None, "sea.jpg", b"sea");

    let before = app.run(|| names("application/pdf"));
    let hidden = app.run(|| files::get(&bill));
    app.stand_ins()
        .allow_reading("1", &["application/pdf"], false);
    let pdfs = app.run(|| names("application/pdf"))?;
    let pictures = app.run(|| names("image/*"));
    let entry = app.run(|| files::get(&bill))?;
    let content = app.run(|| files::get(&bill)?.open()?.bytes());
    let state = app.run(|| files::reading(None))?.state;

    assert_eq!(status(before), Some(403));
    assert_eq!(status(hidden), Some(404));
    assert_eq!(pdfs, ["bill.pdf"]);
    assert_eq!(status(pictures), Some(403));
    assert!(!entry.writable);
    assert!(content.is_ok(), "{content:?}");
    assert_eq!(state, ReadingState::Given);
    Ok(())
}

#[test]
fn the_feed_tells_what_is_new_and_what_is_gone_until_it_ends() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let old = app.stand_ins().add_file(None, "old.pdf", b"old");
    app.stand_ins()
        .allow_reading("1", &["application/pdf"], false);
    let first = heard(&mut app)?;

    let new = app.stand_ins().add_file(None, "new.pdf", b"new");
    app.stand_ins().write_file(&new, b"newer");
    let second = heard(&mut app)?;
    app.stand_ins().remove_file(&old);
    let third = heard(&mut app)?;
    let kept = app.run(|| files::still(None, &[old.clone(), new.clone()]))?;
    app.stand_ins().take_back_reading("1");
    let last = heard(&mut app)?;
    let after = app.run(|| files::still(None, std::slice::from_ref(&new)))?;

    assert_eq!(first.changed, std::slice::from_ref(&old));
    assert_eq!(second.changed, std::slice::from_ref(&new));
    assert_eq!(third.gone, std::slice::from_ref(&old));
    assert_eq!(kept, std::slice::from_ref(&new));
    assert_eq!(last.ended, ["1"]);
    assert!(after.is_empty(), "{after:?}");
    Ok(())
}

#[test]
fn files_shared_with_a_person_count_only_if_they_said_so() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let file = app.stand_ins().add_file(None, "theirs.pdf", b"x");
    app.stand_ins().add_person("2", "Ben");
    app.stand_ins()
        .share_file(&file, Grantee::User("2".to_owned()), false);

    app.stand_ins()
        .allow_reading("2", &["application/pdf"], false);
    app.sign_in("2", "Ben");
    let own_only = app.run(|| names("application/pdf"))?;
    app.stand_ins()
        .allow_reading("2", &["application/pdf"], true);
    let with_shared = app.run(|| names("application/pdf"))?;
    let of_another = app.run(|| files::reading(Some("1")));

    assert!(own_only.is_empty(), "{own_only:?}");
    assert_eq!(with_shared, ["theirs.pdf"]);
    assert_eq!(status(of_another), Some(403));
    Ok(())
}

#[test]
fn an_assistant_and_a_webhook_read_nothing_by_consent() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    app.stand_ins().add_file(None, "bill.pdf", b"bill");
    app.stand_ins()
        .allow_reading("1", &["application/pdf"], false);

    let asked = app.tool("pdfs", &acloud::serde_json::json!({}));
    let reported = app.report("scan", "1", b"");
    let own = app.run(|| names("application/pdf"))?;

    assert_eq!(status(asked), Some(403));
    assert_eq!(status(reported), Some(500));
    assert_eq!(own, ["bill.pdf"]);
    Ok(())
}

#[test]
fn without_consent_reading_is_denied() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let bill = app.stand_ins().add_file(None, "bill.pdf", b"bill");

    let listed = app.run(|| names("application/pdf"));
    let fed = app.run(|| files::changes(None, None, 500));
    app.stand_ins()
        .allow_reading("1", &["application/pdf"], false);
    let other_kind = app.run(|| names("image/*"));

    assert_eq!(status(listed), Some(403), "{bill}");
    assert_eq!(status(fed), Some(403));
    assert_eq!(status(other_kind), Some(403));
    Ok(())
}

#[test]
fn a_chosen_file_is_not_pictured_in_the_name_of_a_consent() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let sea = app.stand_ins().add_file(None, "sea.jpg", b"sea");
    app.stand_ins().give_file("1", &sea, false);

    let chosen = app.run(|| files::picture(None, &sea));
    let named = app.run(|| files::picture(Some("1"), &sea));

    assert!(chosen.is_ok(), "{chosen:?}");
    assert_eq!(status(named), Some(404));
    Ok(())
}

#[test]
fn a_manifest_without_reads_all_reads_nothing() -> Result<()> {
    let undeclared = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/declared");
    let mut app = TestApp::start(undeclared)?;
    app.stand_ins()
        .allow_reading("1", &["application/pdf"], false);

    let state = app.run(|| files::reading(None));
    let listed = app.run(|| names("application/pdf"));

    assert_eq!(status(state), Some(404));
    assert_eq!(status(listed), Some(404));
    Ok(())
}

fn planned(app: &mut TestApp) -> Vec<String> {
    let jobs = app.stand_ins().jobs.clone();
    jobs.into_iter().map(|job| job.input).collect()
}

#[test]
fn an_assistant_looks_up_nothing_that_only_consent_reaches() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let bill = app.stand_ins().add_file(None, "bill.pdf", b"bill");
    app.stand_ins()
        .allow_reading("1", &["application/pdf"], false);

    let asked = app.tool("look", &acloud::serde_json::json!({ "id": bill }));
    let own = app.run(|| files::get(&bill));

    assert_eq!(status(asked), Some(404));
    assert!(own.is_ok(), "{own:?}");
    Ok(())
}

#[test]
fn what_an_assistant_plans_is_a_job_of_its_own() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    let nothing = acloud::serde_json::json!({});
    app.run(|| work::REMIND.key("month").enqueue(&1))?;
    app.tool("plan", &nothing)?;
    let both = planned(&mut app);

    app.tool("forget", &nothing)?;
    let persons = planned(&mut app);
    app.tool("plan", &nothing)?;
    app.run(|| work::REMIND.cancel("month"))?;
    let assistants = planned(&mut app);

    assert_eq!(both, ["1", "2"]);
    assert_eq!(persons, ["1"]);
    assert_eq!(assistants, ["2"]);
    Ok(())
}

#[test]
fn a_job_an_assistant_planned_reads_nothing_by_consent() -> Result<()> {
    let mut app = TestApp::start(folder())?;
    app.stand_ins()
        .allow_reading("1", &["application/pdf"], false);
    app.tool("later", &acloud::serde_json::json!({}))?;

    let ran = app.run_jobs();

    assert!(ran.is_err(), "{ran:?}");
    Ok(())
}
