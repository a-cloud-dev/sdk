#![cfg(feature = "testing")]
//! What a plugin does with the things of a person who is gone.

use std::path::Path;

use acloud::events::platform;
use acloud::farewell::{Decided, Farewell, GivenTo, leave_later};
use acloud::prelude::*;
use acloud::search;
use acloud::testing::TestApp;

#[acloud::resource("view", "share")]
#[derive(Table)]
pub struct Note {
    id: Id,
    #[person(goes)]
    owner: String,
}

#[acloud::events]
mod heard {
    use acloud::prelude::*;

    use super::{Decided, Farewell, GivenTo, platform};

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(gone: Farewell) -> Result<()> {
        let given_to = gone.given_to()?;
        for thing in gone.things()? {
            match &given_to {
                GivenTo::TeamFolder(_) if thing.shares.is_empty() => {
                    gone.leave(&thing, " rosa@example.org\n", 2048)?;
                    gone.leave(&thing, "rosa@example.org", 2048)?;
                }
                GivenTo::Person(to) => gone.hand_over(&thing, to)?,
                _ if thing.shares.is_empty() => gone.unregister(&thing)?,
                _ => {
                    let taken = gone.unregister(&thing).is_ok();
                    let to = |id: &str| gone.hand_over(&thing, id).is_ok();
                    acloud::log::info!("taken {taken} reader {} sharer {}", to("8"), to("9"));
                }
            }
        }
        acloud::log::info!("{} left {}", gone.person(), gone.things()?.len());
        Ok(())
    }

    #[on(platform::THING_HANDED_OVER)]
    fn handed_over(thing: Decided) -> Result<()> {
        let owner = thing.new_owner()?;
        acloud::log::info!("{} {} goes to {owner:?}", thing.kind(), thing.id());
        match (thing.id(), owner) {
            ("13", Some(_)) => Err(Error::invalid("not yet")),
            _ => Ok(()),
        }
    }

    #[on(platform::THING_DELETED)]
    fn deleted(thing: Decided) -> Result<()> {
        acloud::log::info!("{} is deleted, {:?}", thing.id(), thing.new_owner()?);
        match thing.id() {
            "13" => Err(Error::invalid("not yet")),
            _ => Ok(()),
        }
    }

    #[on(platform::GROUP_REMOVED)]
    fn group_removed(gone: Farewell) -> Result<()> {
        gone.given_to().map(|_| ())
    }
}

#[acloud::jobs]
mod nightly {
    use acloud::prelude::*;

    #[job]
    fn tidy() -> Result<()> {
        let found = acloud::standing_of(&["1", "5", "7", "8", "9", "x"])?;
        acloud::log::info!("{found:?}");
        Ok(())
    }

    #[job]
    fn leave(id: i64) -> Result<()> {
        crate::leave_later(&crate::Note::item(id), "Locked", None)
    }
}

fn may(app: &mut TestApp, person: &str, note: i64, action: &str) -> Result<bool> {
    app.sign_in(person, person);
    app.run(|| Note::item(note).can(action))
}

fn entry(id: &str, notes: &[i64]) -> search::Entry {
    search::Entry {
        id: id.to_owned(),
        about: notes
            .iter()
            .map(|note| acloud::Subject::new("note", *note))
            .collect(),
        title: id.to_owned(),
        text: String::new(),
        path: "/".to_owned(),
        changed_at: Timestamp::now(),
    }
}

fn world() -> Result<TestApp> {
    let mut app = TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))?;
    for (id, name) in [("7", "Rosa"), ("8", "Ben"), ("9", "Ida")] {
        app.stand_ins().add_person(id, name);
    }
    app.sign_in("7", "Rosa");
    app.run(|| {
        for id in [1, 2] {
            Note::item(id).register()?;
        }
        Note::item(2).share(&Grantee::User("8".to_owned()), &["view"])?;
        Note::item(2).share(&Grantee::User("9".to_owned()), &["view", "share"])?;
        search::put(&[
            entry("own", &[1]),
            entry("both", &[1, 2]),
            entry("others", &[2]),
        ])
    })?;
    app.sign_in("8", "Ben");
    app.run(|| {
        Note::item(3).register()?;
        Note::item(3).share(&Grantee::User("7".to_owned()), &["view", "share"])
    })?;
    Ok(app)
}

#[test]
fn what_others_have_is_not_taken_from_them_and_goes_only_to_one_who_may_share_it() -> Result<()> {
    let mut app = world()?;

    app.stand_ins().remove_person("7", GivenTo::Nobody);
    app.deliver(platform::PERSON_REMOVED, "7")?;

    let log = app.log().join("\n");
    assert!(
        log.contains("taken false reader false sharer true"),
        "{log}"
    );
    assert!(log.contains("7 left 0"), "{log}");
    let entries: Vec<String> = app.stand_ins().search.keys().cloned().collect();
    assert_eq!(entries, ["others"]);
    assert!(may(&mut app, "9", 2, "share")? && may(&mut app, "8", 2, "view")?);
    assert!(!may(&mut app, "8", 1, "view")?);
    Ok(())
}

#[test]
fn a_thing_of_somebody_who_is_still_there_stays_theirs() -> Result<()> {
    let mut app = world()?;

    app.stand_ins()
        .remove_person("7", GivenTo::Person("9".to_owned()));
    app.deliver(platform::PERSON_REMOVED, "7")?;

    assert!(may(&mut app, "8", 3, "share")? && !may(&mut app, "9", 3, "view")?);
    Ok(())
}

#[test]
fn the_chosen_person_gets_everything() -> Result<()> {
    let mut app = world()?;

    app.stand_ins()
        .remove_person("7", GivenTo::Person("9".to_owned()));
    app.deliver(platform::PERSON_REMOVED, "7")?;

    assert!(may(&mut app, "9", 1, "share")? && may(&mut app, "9", 2, "share")?);
    assert!(!may(&mut app, "8", 2, "share")?);
    Ok(())
}

#[test]
fn a_farewell_needs_somebody_who_is_gone_and_the_event_about_them() -> Result<()> {
    let mut app = world()?;

    assert!(app.deliver(platform::PERSON_REMOVED, "8").is_err());
    assert!(app.deliver(platform::GROUP_REMOVED, "7").is_err());
    Ok(())
}

#[test]
fn a_job_asks_who_is_still_there_and_a_person_does_not() -> Result<()> {
    let mut app = world()?;
    app.stand_ins().add_person("5", "Uma");
    app.sign_in("9", "Ida");
    app.run(|| {
        Note::item(4).register()?;
        Note::item(4).share(&Grantee::Everyone, &["view"])
    })?;
    app.sign_in("1", "Ada");
    app.stand_ins().send_away("8");
    app.stand_ins().remove_person("7", GivenTo::Nobody);

    app.run_job("tidy", "")?;

    let told = "[Unknown, Unknown, Gone, Away, Active, Unknown]";
    assert!(app.log().join("\n").contains(told), "{:?}", app.log());
    assert!(app.run(|| acloud::standing_of(&["7"]).map(|_| ())).is_err());
    Ok(())
}

fn left(app: &mut TestApp) -> Vec<String> {
    let left = app.stand_ins().left().into_iter();
    left.map(|one| format!("{} {} {} {:?}", one.kind, one.id, one.name, one.size))
        .collect()
}

#[test]
fn what_is_left_to_administrators_goes_to_the_person_they_choose() -> Result<()> {
    let mut app = world()?;
    app.stand_ins()
        .remove_person("7", GivenTo::TeamFolder("3".to_owned()));
    app.deliver(platform::PERSON_REMOVED, "7")?;
    assert_eq!(left(&mut app), ["note 1 rosa@example.org Some(2048)"]);
    assert!(app.stand_ins().search.keys().all(|id| id == "others"));

    app.hand_over_left("note", 1, "9")?;

    let log = app.log().join("\n");
    assert!(log.contains("note 1 goes to Some(\"9\")"), "{log}");
    assert!(may(&mut app, "9", 1, "share")?);
    assert!(left(&mut app).is_empty());
    assert!(app.hand_over_left("note", 1, "8").is_err());
    Ok(())
}

#[test]
fn a_job_leaves_what_nobody_has_and_its_deletion_is_confirmed_by_the_handler() -> Result<()> {
    let mut app = world()?;
    app.run_job("leave", "12")?;
    app.run_job("leave", "13")?;
    assert_eq!(
        left(&mut app),
        ["note 12 Locked None", "note 13 Locked None"]
    );
    assert!(app.run_job("leave", "2").is_err(), "Rosa has it");
    assert!(app.run(|| leave_later(&Note::item(14), "Mine", 1)).is_err());

    app.delete_left("note", 12)?;
    assert!(app.delete_left("note", 13).is_err());

    app.run_job("leave", "12")?;
    assert!(
        app.run_job("leave", "13").is_err(),
        "it is still to be deleted"
    );
    Ok(())
}

fn given_to_ben_without_an_answer(then: GivenTo) -> Result<TestApp> {
    let mut app = world()?;
    app.run_job("leave", "13")?;
    assert!(app.hand_over_left("note", 13, "8").is_err());
    assert!(left(&mut app).is_empty());
    app.stand_ins().remove_person("8", then);
    Ok(app)
}

#[test]
fn a_thing_whose_new_owner_goes_before_the_answer_is_left_again() -> Result<()> {
    let folder = || GivenTo::TeamFolder("3".to_owned());
    let mut app = given_to_ben_without_an_answer(folder())?;
    app.deliver(platform::PERSON_REMOVED, "8")?;
    assert_eq!(left(&mut app), ["note 13 rosa@example.org Some(2048)"]);
    assert!(app.repeat_decision("note", 13).is_err());

    let mut app = given_to_ben_without_an_answer(folder())?;
    app.repeat_decision("note", 13)?;
    assert_eq!(left(&mut app), ["note 13 Locked None"]);
    app.deliver(platform::PERSON_REMOVED, "8")?;
    assert_eq!(left(&mut app), ["note 13 rosa@example.org Some(2048)"]);
    Ok(())
}

#[test]
fn a_thing_whose_new_owner_goes_belongs_to_whom_their_things_went() -> Result<()> {
    let mut app = given_to_ben_without_an_answer(GivenTo::Person("9".to_owned()))?;

    app.deliver(platform::PERSON_REMOVED, "8")?;

    assert!(may(&mut app, "9", 13, "share")?);
    assert!(left(&mut app).is_empty());
    Ok(())
}

#[test]
fn a_job_leaves_nothing_a_chosen_person_gets_and_no_more_than_the_list_takes() -> Result<()> {
    let mut app = world()?;
    app.stand_ins()
        .remove_person("7", GivenTo::Person("9".to_owned()));
    assert!(app.run_job("leave", "1").is_err());

    for id in 100..1100 {
        app.run_job("leave", &id.to_string())?;
    }

    assert!(app.run_job("leave", "1100").is_err());
    app.run_job("leave", "100")
}
