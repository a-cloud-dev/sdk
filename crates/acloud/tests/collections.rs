#![cfg(feature = "testing")]
//! Calendars and address books against the test support, which follows the
//! rules and limits of the server.

use std::path::Path;

use acloud::collections::scheduling::{self, Rsvp};
use acloud::collections::{self, Alarm, Batch, Details, Filter, Key, Kind, Role, Version};
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::testing::TestApp;
use acloud::{ErrorKind, Subject, Timestamp};

#[derive(Table)]
pub struct Note {
    id: Id,
    title: String,
    done: bool,
}

#[acloud::on_alarm]
fn ring(alarm: Alarm) -> Result<()> {
    Note::insert(NewNote {
        title: format!("{} for {}", alarm.title, alarm.person),
        done: false,
    })?;
    Notification::new("reminder", &alarm.about, "/").send(&[alarm.person])?;
    Ok(())
}

const ADA: &str = "1";
const BEN: &str = "2";

fn app() -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))
}

fn event(uid: &str, title: &str, start: &str, end: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:{uid}\r\n\
         SUMMARY:{title}\r\nDTSTART:{start}\r\nDTEND:{end}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

fn meeting(uid: &str) -> String {
    event(uid, "Planning", "20270301T090000Z", "20270301T100000Z")
}

fn own() -> Result<String> {
    let mut all = collections::all(Kind::Calendar)?;
    Ok(all.remove(0).id)
}

fn at(seconds: i64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

const MARCH_FIRST: i64 = 1_803_859_200;
const DAY: i64 = 86_400;

#[test]
fn the_default_calendar_is_there_and_objects_are_saved() -> Result<()> {
    let mut app = app()?;
    app.run(|| {
        let all = collections::all(Kind::Calendar)?;
        assert_eq!(
            (all.len(), all[0].is_default, all[0].role),
            (1, true, Role::Owner)
        );
        let calendar = all[0].id.as_str();

        let applied = Batch::new().add(calendar, "a", meeting("a")).apply()?;
        assert_eq!(applied.items.len(), 1);
        let found = collections::get(&[Key::new(calendar, "a")])?.items;
        assert_eq!(
            (found[0].component.as_str(), found[0].masked),
            ("VEVENT", false)
        );
        assert_eq!(Some(&found[0].etag), applied.items[0].etag.as_ref());

        let entries = collections::entries(&[calendar], &Filter::default(), None, 50)?;
        assert_eq!(
            (entries.total, entries.items[0].title.as_str()),
            (1, "Planning")
        );

        let span = collections::between(&[calendar], at(MARCH_FIRST), at(MARCH_FIRST + DAY), None)?;
        assert_eq!(span.occurrences[0].start, at(MARCH_FIRST + 9 * 3600));
        Ok(())
    })
}

#[test]
fn an_event_takes_place_at_its_own_start_and_not_at_that_of_its_time_zone() -> Result<()> {
    let mut app = app()?;
    app.run(|| {
        let calendar = own()?;
        let zone = "BEGIN:VTIMEZONE\r\nTZID:Europe/Berlin\r\nBEGIN:STANDARD\r\nDTSTART:19701025T030000\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT";
        let data = meeting("a").replace("BEGIN:VEVENT", zone);
        Batch::new().add(&calendar, "a", data).apply()?;
        Batch::new().add(&calendar, "b", meeting("b")).apply()?;
        let at = Timestamp::from_unix_seconds;

        let long_ago = collections::between(&[&calendar], at(0), at(30_000_000), None)?;
        let all = collections::between(&[&calendar], at(1_800_000_000), at(1_830_000_000), None)?;

        assert!(long_ago.occurrences.is_empty());
        assert_eq!(all.occurrences.len(), 2);
        assert_eq!(all.occurrences[0].start, all.occurrences[1].start);
        Ok(())
    })
}

#[test]
fn an_imported_event_is_saved_without_inviting_anybody() -> Result<()> {
    let mut app = app()?;
    let calendar = app.run(own)?;
    app.run(|| {
        Batch::new()
            .add(&calendar, "a", meeting("a"))
            .quietly()
            .apply()?;
        Batch::new().add(&calendar, "b", meeting("b")).apply()
    })?;

    let stand_ins = app.stand_ins();
    assert!(stand_ins.calendars.was_quiet(&Key::new(&calendar, "a")));
    assert!(!stand_ins.calendars.was_quiet(&Key::new(&calendar, "b")));
    Ok(())
}

#[test]
fn a_change_of_an_older_version_is_refused_and_nothing_of_it_is_saved() -> Result<()> {
    let mut app = app()?;
    app.run(|| {
        let calendar = own()?;
        Batch::new().add(&calendar, "a", meeting("a")).apply()?;
        let first = collections::get(&[Key::new(&calendar, "a")])?
            .items
            .remove(0);
        Batch::new().replace(&first, meeting("a")).apply()?;

        let refused = Batch::new()
            .add(&calendar, "b", meeting("b"))
            .remove(&first)
            .apply();
        assert_eq!(refused.unwrap_err().kind(), ErrorKind::Conflict);
        let again = Batch::new().add(&calendar, "a", meeting("a")).apply();
        assert_eq!(again.unwrap_err().kind(), ErrorKind::Conflict);
        let wrong = Batch::new().add(&calendar, "c", meeting("d")).apply();
        assert_eq!(wrong.unwrap_err().kind(), ErrorKind::Invalid);
        assert_eq!(collections::objects(&calendar, None, 500)?.items.len(), 1);
        Ok(())
    })
}

#[test]
fn a_version_the_plugin_kept_is_changed_without_reading_it_again() -> Result<()> {
    let mut app = app()?;
    app.run(|| {
        let calendar = own()?;
        let key = Key::new(&calendar, "a");
        Batch::new().add(&calendar, "a", meeting("a")).apply()?;
        let first = collections::get(std::slice::from_ref(&key))?
            .items
            .remove(0);
        let kept = Version::new(key.clone(), first.etag);

        Batch::new()
            .replace(
                kept.clone(),
                event("a", "Moved", "20260301T100000Z", "20260301T110000Z"),
            )
            .apply()?;
        let now = collections::get(&[key])?.items.remove(0);
        assert!(now.data.contains("Moved"));

        let late = Batch::new().remove(kept).apply();
        assert_eq!(late.unwrap_err().kind(), ErrorKind::Conflict);
        Ok(())
    })
}

#[test]
fn changes_are_told_from_a_token_on() -> Result<()> {
    let mut app = app()?;
    app.run(|| {
        let calendar = own()?;
        Batch::new().add(&calendar, "a", meeting("a")).apply()?;
        let first = collections::changes(&calendar, None, 100)?;
        assert_eq!(first.changed.len(), 1);

        let found = first.changed[0].clone();
        Batch::new()
            .remove(&found)
            .add(&calendar, "b", meeting("b"))
            .apply()?;
        let next = collections::changes(&calendar, Some(&first.token), 100)?;
        assert_eq!(
            (next.changed.len(), next.removed, next.more),
            (1, vec!["a".to_owned()], false)
        );
        let unknown = collections::changes(&calendar, Some("no"), 100);
        assert_eq!(unknown.unwrap_err().kind(), ErrorKind::Invalid);
        Ok(())
    })
}

#[test]
fn the_limits_of_the_server_hold() -> Result<()> {
    let mut app = app()?;
    app.run(|| {
        let calendar = own()?;
        let many = (0..201).fold(Batch::new(), |batch, n| {
            batch.add(&calendar, &n.to_string(), meeting(&n.to_string()))
        });
        assert_eq!(many.apply().unwrap_err().kind(), ErrorKind::Limit);
        let keys: Vec<Key> = (0..201)
            .map(|n| Key::new(&calendar, n.to_string()))
            .collect();
        assert_eq!(
            collections::get(&keys).unwrap_err().kind(),
            ErrorKind::Limit
        );
        let filter = Filter {
            text: Some("a".repeat(101)),
            category: None,
        };
        let long = collections::entries(&[&calendar], &filter, None, 10);
        assert_eq!(long.unwrap_err().kind(), ErrorKind::Limit);
        let wide = collections::between(&[&calendar], at(0), at(428 * DAY), None);
        assert_eq!(wide.unwrap_err().kind(), ErrorKind::Invalid);
        let unnamed = collections::create(Kind::Calendar, &Details::default());
        assert_eq!(unnamed.unwrap_err().kind(), ErrorKind::Invalid);
        Ok(())
    })
}

#[test]
fn a_shared_calendar_is_used_with_the_given_role() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().add_person(BEN, "Ben");
    let team = app.run(|| {
        let details = Details {
            name: "Team".to_owned(),
            ..Details::default()
        };
        let team = collections::create(Kind::Calendar, &details)?;
        Batch::new().add(&team.id, "a", meeting("a")).apply()?;
        collections::grant(&team.id, &Grantee::User(BEN.to_owned()), Role::Busy)?;
        Ok(team.id)
    })?;

    app.sign_in(BEN, "Ben");
    app.run(|| {
        let all = collections::all(Kind::Calendar)?;
        let shared = all.iter().find(|found| found.id == team);
        assert_eq!(shared.map(|found| found.role), Some(Role::Busy));
        let found = collections::get(&[Key::new(&team, "a")])?.items.remove(0);
        assert_eq!(
            (found.masked, found.data.contains("Planning")),
            (true, false)
        );
        let refused = Batch::new().add(&team, "b", meeting("b")).apply();
        assert_eq!(refused.unwrap_err().kind(), ErrorKind::Denied);
        let renamed = collections::delete(&team);
        assert_eq!(renamed.unwrap_err().kind(), ErrorKind::Denied);
        collections::leave(&team)?;
        assert_eq!(collections::all(Kind::Calendar)?.len(), 1);
        Ok(())
    })?;

    app.sign_in(ADA, "Ada");
    app.run(|| {
        let shares = collections::shares(&team)?;
        collections::revoke(&team, &shares[0].id)?;
        assert!(collections::shares(&team)?.is_empty());
        Ok(())
    })
}

#[test]
fn invitations_are_answered_and_busy_times_are_seen() -> Result<()> {
    let mut app = app()?;
    let calendar = app.run(own)?;
    let key = Key::new(&calendar, "a");
    app.run(|| Batch::new().add(&calendar, "a", meeting("a")).apply())?;
    app.stand_ins().calendars.invite(ADA, &key, "Ben");
    app.stand_ins()
        .calendars
        .busy(BEN, at(MARCH_FIRST), at(MARCH_FIRST + 3600));
    app.run(|| {
        let waiting = scheduling::invitations(10)?;
        assert_eq!(
            (waiting[0].title.as_str(), waiting[0].organizer.as_str()),
            ("Planning", "Ben")
        );
        scheduling::respond(&key, Rsvp::Accepted)?;
        assert!(scheduling::invitations(10)?.is_empty());
        let other = Key::new(&calendar, "none");
        let uninvited = scheduling::respond(&other, Rsvp::Declined);
        assert!(uninvited.is_err());

        let times = scheduling::free_busy(&[BEN], at(MARCH_FIRST), at(MARCH_FIRST + DAY))?;
        assert_eq!(times[0].spans.len(), 1);
        Ok(())
    })
}

#[test]
fn people_are_invited_by_the_address_of_their_id() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().add_person(BEN, "Ben");
    app.run(|| {
        let mine = scheduling::my_addresses()?;
        let named = scheduling::addresses(&[BEN, ADA])?;
        assert_eq!(named[1], mine[0]);
        assert_eq!(named[0], format!("principal:principals/users/{BEN}"));
        let unknown = scheduling::addresses(&[BEN, "999"]);
        assert_eq!(
            unknown.map_err(|error| error.kind()),
            Err(ErrorKind::NotFound)
        );
        Ok(())
    })
}

#[test]
fn a_due_alarm_reaches_the_handler() -> Result<()> {
    let mut app = app()?;
    let calendar = app.run(own)?;
    app.run(|| Batch::new().add(&calendar, "a", meeting("a")).apply())?;
    app.ring(&Key::new(&calendar, "a"))?;
    let notes = app.run(|| Note::query().all())?;
    assert_eq!(notes[0].title, "Planning for 1");
    assert_eq!(app.stand_ins().notifications[0].0, [ADA]);
    Ok(())
}

fn tell(about: Subject) -> Result<u32> {
    let everybody = [ADA.to_owned(), BEN.to_owned()];
    Notification::new("reminder", about, "/").send(&everybody)
}

#[test]
fn only_people_who_can_read_a_calendar_hear_about_it() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().add_person(BEN, "Ben");
    let calendar = app.run(own)?;
    let ben = Grantee::User(BEN.to_owned());
    app.run(|| Batch::new().add(&calendar, "a", meeting("a")).apply())?;

    let told = app.run(|| {
        let about = || Subject::new("calendar", &calendar);
        let alone = tell(about())?;
        collections::grant(&calendar, &ben, Role::Busy)?;
        let busy = tell(about())?;
        let share = collections::grant(&calendar, &ben, Role::View)?;
        let viewing = tell(about())?;
        let mistaken = tell(Subject::new("address-book", &calendar))?;
        collections::revoke(&calendar, &share.id)?;
        let withdrawn = tell(about())?;
        collections::grant(&calendar, &ben, Role::View)?;
        Ok([alone, busy, viewing, mistaken, withdrawn])
    })?;
    assert_eq!(told, [1, 1, 2, 0, 1]);

    let undeclared = app.run(|| tell(Subject::new("wish", 1))).unwrap_err();
    assert_eq!(undeclared.kind(), ErrorKind::Invalid);
    assert!(format!("{undeclared:?}").contains("nobody can see `wish`"));

    app.sign_in(BEN, "Ben");
    let rung = app.ring(&Key::new(&calendar, "a")).unwrap_err();
    assert_eq!(rung.kind(), ErrorKind::Denied);
    Ok(())
}
