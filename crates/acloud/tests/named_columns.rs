#![cfg(feature = "testing")]

use std::path::Path;

use acloud::http::Page;
use acloud::prelude::*;
use acloud::testing::TestApp;

#[derive(Table)]
pub struct Project {
    id: Id,
    #[unique]
    name: String,
}

#[derive(Table)]
pub struct Note {
    id: Id,
    title: String,
    done: bool,
    rank: Option<i32>,
    #[references(Project)]
    project: Option<Id>,
    version: Version,
}

#[derive(Debug, PartialEq, Fields)]
#[fields(Note)]
struct Headline {
    title: String,
}

#[derive(Debug, PartialEq, Fields)]
#[fields(Note)]
struct Ranked {
    rank: Option<i32>,
    title: String,
}

fn app() -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))
}

fn note(title: &str, done: bool, rank: Option<i32>) -> NewNote {
    NewNote {
        title: title.to_owned(),
        done,
        rank,
        project: None,
    }
}

#[test]
fn a_query_reads_only_the_named_columns_and_keeps_its_filter_order_and_page() -> Result<()> {
    let mut app = app()?;
    let (all, second, one) = app.run(|| {
        Note::insert_all([
            note("c", false, Some(1)),
            note("a", false, None),
            note("d", true, None),
            note("b", false, Some(2)),
        ])?;
        let open = || Note::query().filter(Note::DONE.eq(false)).order_by("title");
        let page = Page {
            offset: 1,
            limit: 1,
        };
        Ok::<_, Error>((
            open().only::<Headline>().all()?,
            open().page(page).only::<Ranked>().all()?,
            open().only::<Ranked>().page(page).first()?,
        ))
    })?;

    let titles: Vec<_> = all.into_iter().map(|headline| headline.title).collect();
    assert_eq!(titles, ["a", "b", "c"]);
    let wanted = Ranked {
        rank: Some(2),
        title: "b".to_owned(),
    };
    assert_eq!(second, [wanted]);
    assert_eq!(one.map(|row| row.title), Some("b".to_owned()));
    let log = app.log().join("\n");
    assert!(!log.contains("panic"), "{log}");
    Ok(())
}
