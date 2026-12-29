#![cfg(feature = "testing")]
//! What a plugin does with the things of a person who is gone.

use std::path::Path;

use acloud::events::platform;
use acloud::farewell::{Farewell, GivenTo};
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

    use super::{Farewell, GivenTo, platform};

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(gone: Farewell) -> Result<()> {
        let given_to = gone.given_to()?;
        for thing in gone.things()? {
            let holder = thing.shares.iter().find_map(|share| match &share.grantee {
                Grantee::User(id) => Some(id.clone()),
                _ => None,
            });
            match (&given_to, holder) {
                (GivenTo::Person(to), _) => gone.hand_over(&thing, to)?,
                (_, Some(holder)) => gone.hand_over(&thing, &holder)?,
                _ => gone.unregister(&thing)?,
            }
        }
        acloud::log::info!("{} left {}", gone.person(), gone.things()?.len());
        Ok(())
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
        let found = acloud::standing_of(&["1", "7", "8", "9", "x"])?;
        acloud::log::info!("{found:?}");
        Ok(())
    }
}

fn may(app: &mut TestApp, person: &str, note: i64, action: &str) -> Result<bool> {
    app.sign_in(person, person);
    app.run(|| Note::item(note).can(action))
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
        search::put(&[search::Entry {
            id: "1".to_owned(),
            about: vec![acloud::Subject::new("note", 1)],
            title: "own".to_owned(),
            text: String::new(),
            path: "/".to_owned(),
            changed_at: Timestamp::now(),
        }])
    })?;
    Ok(app)
}

#[test]
fn what_nobody_else_has_goes_and_the_rest_gets_an_owner() -> Result<()> {
    let mut app = world()?;

    app.stand_ins().remove_person("7", GivenTo::Nobody);
    app.deliver(platform::PERSON_REMOVED, "7")?;

    assert!(app.log().join("\n").contains("7 left 0"));
    assert!(app.stand_ins().search.is_empty());
    assert!(may(&mut app, "8", 2, "share")?);
    assert!(!may(&mut app, "8", 1, "view")?);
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
    app.sign_in("1", "Ada");
    app.stand_ins().send_away("8");
    app.stand_ins().remove_person("7", GivenTo::Nobody);

    app.run_job("tidy", "")?;

    let told = "[Active, Gone, Away, Active, Unknown]";
    assert!(app.log().join("\n").contains(told), "{:?}", app.log());
    assert!(app.run(|| acloud::standing_of(&["7"]).map(|_| ())).is_err());
    Ok(())
}
