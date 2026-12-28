#![cfg(feature = "testing")]
//! Going through everything a search finds, page by page.

use std::path::{Path, PathBuf};

use acloud::prelude::*;
use acloud::search;
use acloud::sharing::Grantee;
use acloud::testing::TestApp;
use acloud::{ErrorKind, Timestamp};

#[acloud::resource("view", "share")]
struct Folder;

fn app() -> Result<TestApp> {
    let folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app");
    let mut app = TestApp::start(folder)?;
    app.stand_ins().add_person("2", "Robin");
    app.run(|| {
        Folder::item(1).register()?;
        Folder::item(2).register()
    })?;
    Ok(app)
}

fn mail(number: i64, folder: i64, title: &str) -> search::Entry {
    search::Entry {
        id: format!("m{number:03}"),
        about: vec![Subject::new("folder", folder)],
        title: title.into(),
        text: "Seen in the garden".into(),
        path: format!("/{number}"),
        changed_at: Timestamp::from_unix_seconds(number),
    }
}

fn fill(app: &mut TestApp, numbers: std::ops::Range<i64>, folder: i64) -> Result<()> {
    let title = |number| if number % 3 == 0 { "Spring" } else { "Autumn" };
    let mails: Vec<_> = numbers.map(|n| mail(n, folder, title(n))).collect();
    app.run(|| search::put(&mails))
}

fn ids(hits: &[search::Hit]) -> Vec<&str> {
    hits.iter().map(|hit| hit.id.as_str()).collect()
}

#[test]
fn a_loop_goes_through_all_hits_the_last_changed_first() -> Result<()> {
    let mut app = app()?;
    fill(&mut app, 0..700, 1)?;

    let hits: Vec<search::Hit> = app.run(|| search::newest("spring").into_iter().collect())?;
    let first: Vec<search::Hit> =
        app.run(|| search::newest("spring").into_iter().take(2).collect())?;

    assert_eq!(hits.len(), 234);
    assert!(hits.is_sorted_by(|a, b| a.changed_at > b.changed_at));
    assert_eq!(ids(&first), ["m699", "m696"]);
    Ok(())
}

#[test]
fn a_page_says_where_the_next_begins_even_when_it_is_not_full() -> Result<()> {
    let mut app = app()?;
    fill(&mut app, 0..150, 1)?;
    let page = |app: &mut TestApp, after: Option<String>, limit| {
        app.run(|| search::newest("spring").after(after.as_deref()).page(limit))
    };

    let first = page(&mut app, None, 2)?;
    app.run(|| search::put(&[mail(900, 1, "Spring")]))?;
    let second = page(&mut app, first.next.clone(), 2)?;
    let short = page(&mut app, None, 100)?;
    let rest = page(&mut app, short.next.clone(), 100)?;

    assert_eq!(ids(&first.hits), ["m147", "m144"]);
    assert_eq!(ids(&second.hits), ["m141", "m138"]);
    assert!(short.hits.len() < 100 && short.next.is_some(), "{short:?}");
    assert_eq!(short.hits.len() + rest.hits.len(), 51);
    assert_eq!(rest.next, None);
    Ok(())
}

#[test]
fn a_next_belongs_to_its_search_and_its_person() -> Result<()> {
    let mut app = app()?;
    fill(&mut app, 0..30, 1)?;
    let folder = Subject::new("folder", 1);
    let next = app.run(|| search::newest("spring").page(2))?.next;
    let after = next.as_deref();

    let refused = |app: &mut TestApp, search: search::Newest| {
        let error = app.run(|| search.page(2)).expect_err("a foreign `next`");
        assert_eq!(error.kind(), ErrorKind::Invalid, "{error:?}");
    };

    refused(&mut app, search::newest("autumn").after(after));
    refused(
        &mut app,
        search::newest("spring").about(&folder).after(after),
    );
    refused(&mut app, search::newest("spring").after(Some("m012")));
    app.sign_in("2", "Robin");
    refused(&mut app, search::newest("spring").after(after));
    Ok(())
}

#[test]
fn only_what_the_person_may_see_and_what_was_asked_about_comes() -> Result<()> {
    let mut app = app()?;
    fill(&mut app, 0..30, 1)?;
    fill(&mut app, 30..60, 2)?;
    let folder = Subject::new("folder", 1);

    let about = app.run(|| search::newest("spring").about(&folder).page(100))?;
    app.sign_in("2", "Robin");
    let theirs = app.run(|| search::newest("spring").page(100))?;

    assert_eq!(about.hits.len(), 10);
    assert_eq!(theirs, search::Found::default());
    Ok(())
}

#[test]
fn unwanted_words_and_words_in_quotes_count_for_titles_and_texts() -> Result<()> {
    let mut app = app()?;
    app.run(|| {
        search::put(&[
            mail(1, 1, "Otter 4 launch"),
            mail(2, 1, "Otter pond"),
            mail(3, 1, "Launch of the otter"),
        ])
    })?;

    for (query, wanted) in [
        ("otter", ["m003", "m002", "m001"].as_slice()),
        ("otter -launch", &["m002"]),
        ("otter -garden", &[]),
        ("\"4 launch\"", &["m001"]),
        ("\"the garden\"", &["m003", "m002", "m001"]),
        ("-launch", &[]),
    ] {
        let newest = app.run(|| search::newest(query).page(10))?;
        let best = app.run(|| search::find(query, None, 10))?;
        assert_eq!(ids(&newest.hits), wanted, "{query}");
        assert_eq!(ids(&best).len(), wanted.len(), "{query}");
    }
    Ok(())
}

#[test]
fn entries_are_told_apart_and_the_unknown_is_in_neither_list() -> Result<()> {
    let mut app = app()?;
    fill(&mut app, 0..150, 1)?;
    fill(&mut app, 150..160, 2)?;
    let ids: Vec<String> = (100..200).map(|n| format!("m{n:03}")).collect();
    let spring = |last: i64| -> (usize, usize) {
        let matching = (100..last).filter(|n| n % 3 == 0).count();
        (matching, (100..last).count() - matching)
    };
    let count = |found: search::Sifted| (found.matching.len(), found.not_matching.len());

    let mine = app.run(|| search::sift("spring", &ids))?;
    let without = app.run(|| search::sift("garden -spring", &ids[..2]))?;
    app.run(|| {
        Folder::item(1)
            .share(&Grantee::Everyone, &["view"])
            .map(drop)
    })?;
    app.sign_in("2", "Robin");
    let theirs = app.run(|| search::sift("spring", &ids))?;

    assert_eq!(count(mine), spring(160));
    assert_eq!(without.matching, ["m100", "m101"]);
    assert_eq!(count(theirs), spring(150));
    Ok(())
}
