#![cfg(feature = "testing")]
//! Address books against the test support, which follows the rules and limits of
//! the server.

use std::path::Path;

use acloud::collections::{self, Batch, Details, Filter, Key, Role, Version};
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::testing::TestApp;
use acloud::{ErrorKind, Subject};

const ADA: &str = "1";
const BEN: &str = "2";

fn app() -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))
}

fn named(uid: &str, name: &str) -> String {
    format!("BEGIN:VCARD\r\nVERSION:3.0\r\nUID:{uid}\r\nFN:{name}\r\nEND:VCARD\r\n")
}

fn card(uid: &str) -> String {
    named(uid, "Grace Hopper")
}

fn own() -> Result<String> {
    Ok(collections::all()?.remove(0).id)
}

#[test]
fn the_default_address_book_is_there_and_objects_are_saved() -> Result<()> {
    let mut app = app()?;
    app.run(|| {
        let all = collections::all()?;
        assert_eq!(
            (all.len(), all[0].is_default, all[0].role),
            (1, true, Role::Owner)
        );
        let book = all[0].id.as_str();

        let applied = Batch::new().add(book, "a", card("a")).apply()?;
        assert_eq!(applied.len(), 1);
        let found = collections::get(&[Key::new(book, "a")])?.items;
        assert_eq!(found[0].data, card("a"));
        assert_eq!(Some(&found[0].etag), applied[0].etag.as_ref());

        let entries = collections::entries(&[book], &Filter::default(), None, 50)?;
        assert_eq!(
            (entries.total, entries.items[0].title.as_str()),
            (1, "Grace Hopper")
        );
        Ok(())
    })
}

#[test]
fn a_change_of_an_older_version_is_refused_and_nothing_of_it_is_saved() -> Result<()> {
    let mut app = app()?;
    app.run(|| {
        let book = own()?;
        Batch::new().add(&book, "a", card("a")).apply()?;
        let first = collections::get(&[Key::new(&book, "a")])?.items.remove(0);
        Batch::new().replace(&first, card("a")).apply()?;

        let refused = Batch::new()
            .add(&book, "b", card("b"))
            .remove(&first)
            .apply();
        assert_eq!(refused.unwrap_err().kind(), ErrorKind::Conflict);
        let again = Batch::new().add(&book, "a", card("a")).apply();
        assert_eq!(again.unwrap_err().kind(), ErrorKind::Conflict);
        let wrong = Batch::new().add(&book, "c", card("d")).apply();
        assert_eq!(wrong.unwrap_err().kind(), ErrorKind::Invalid);
        assert_eq!(collections::objects(&book, None, 500)?.items.len(), 1);
        Ok(())
    })
}

#[test]
fn a_version_the_plugin_kept_is_changed_without_reading_it_again() -> Result<()> {
    let mut app = app()?;
    app.run(|| {
        let book = own()?;
        let key = Key::new(&book, "a");
        Batch::new().add(&book, "a", card("a")).apply()?;
        let first = collections::get(std::slice::from_ref(&key))?
            .items
            .remove(0);
        let kept = Version::new(key.clone(), first.etag);

        Batch::new()
            .replace(kept.clone(), named("a", "Grace Moved"))
            .apply()?;
        let now = collections::get(&[key])?.items.remove(0);
        assert!(now.data.contains("Grace Moved"));

        let late = Batch::new().remove(kept).apply();
        assert_eq!(late.unwrap_err().kind(), ErrorKind::Conflict);
        Ok(())
    })
}

#[test]
fn changes_are_told_from_a_token_on() -> Result<()> {
    let mut app = app()?;
    app.run(|| {
        let book = own()?;
        Batch::new().add(&book, "a", card("a")).apply()?;
        let first = collections::changes(&book, None, 100)?;
        assert_eq!(first.changed.len(), 1);

        let found = first.changed[0].clone();
        Batch::new()
            .remove(&found)
            .add(&book, "b", card("b"))
            .apply()?;
        let next = collections::changes(&book, Some(&first.token), 100)?;
        assert_eq!(
            (next.changed.len(), next.removed, next.more),
            (1, vec!["a".to_owned()], false)
        );
        let unknown = collections::changes(&book, Some("no"), 100);
        assert_eq!(unknown.unwrap_err().kind(), ErrorKind::Invalid);
        Ok(())
    })
}

#[test]
fn the_limits_of_the_server_hold() -> Result<()> {
    let mut app = app()?;
    app.run(|| {
        let book = own()?;
        let many = (0..201).fold(Batch::new(), |batch, n| {
            batch.add(&book, &n.to_string(), card(&n.to_string()))
        });
        assert_eq!(many.apply().unwrap_err().kind(), ErrorKind::Limit);
        let keys: Vec<Key> = (0..201).map(|n| Key::new(&book, n.to_string())).collect();
        assert_eq!(
            collections::get(&keys).unwrap_err().kind(),
            ErrorKind::Limit
        );
        let filter = Filter {
            text: Some("a".repeat(101)),
            category: None,
        };
        let long = collections::entries(&[&book], &filter, None, 10);
        assert_eq!(long.unwrap_err().kind(), ErrorKind::Limit);
        let unnamed = collections::create(&Details::default());
        assert_eq!(unnamed.unwrap_err().kind(), ErrorKind::Invalid);
        Ok(())
    })
}

#[test]
fn a_shared_address_book_is_used_with_the_given_role() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().add_person(BEN, "Ben");
    let team = app.run(|| {
        let details = Details {
            name: "Team".to_owned(),
            ..Details::default()
        };
        let team = collections::create(&details)?;
        Batch::new().add(&team.id, "a", card("a")).apply()?;
        collections::grant(&team.id, &Grantee::User(BEN.to_owned()), Role::View)?;
        Ok(team.id)
    })?;

    app.sign_in(BEN, "Ben");
    app.run(|| {
        let all = collections::all()?;
        let shared = all.iter().find(|found| found.id == team);
        assert_eq!(shared.map(|found| found.role), Some(Role::View));
        let found = collections::get(&[Key::new(&team, "a")])?.items.remove(0);
        assert_eq!(found.data, card("a"));
        let refused = Batch::new().add(&team, "b", card("b")).apply();
        assert_eq!(refused.unwrap_err().kind(), ErrorKind::Denied);
        let renamed = collections::delete(&team);
        assert_eq!(renamed.unwrap_err().kind(), ErrorKind::Denied);
        collections::leave(&team)?;
        assert_eq!(collections::all()?.len(), 1);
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

fn tell(about: Subject) -> Result<u32> {
    let everybody = [ADA.to_owned(), BEN.to_owned()];
    Notification::new("due", about, "/").send(&everybody)
}

#[test]
fn only_people_who_can_read_an_address_book_hear_about_it() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().add_person(BEN, "Ben");
    let book = app.run(own)?;
    let ben = Grantee::User(BEN.to_owned());
    app.run(|| Batch::new().add(&book, "a", card("a")).apply())?;

    let told = app.run(|| {
        let about = || Subject::new("address-book", &book);
        let alone = tell(about())?;
        let share = collections::grant(&book, &ben, Role::View)?;
        let viewing = tell(about())?;
        collections::revoke(&book, &share.id)?;
        let withdrawn = tell(about())?;
        collections::grant(&book, &ben, Role::View)?;
        Ok([alone, viewing, withdrawn])
    })?;
    assert_eq!(told, [1, 2, 1]);

    let undeclared = app.run(|| tell(Subject::new("wish", 1))).unwrap_err();
    assert_eq!(undeclared.kind(), ErrorKind::Invalid);
    assert!(format!("{undeclared:?}").contains("nobody can see `wish`"));
    Ok(())
}
