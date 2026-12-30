#![cfg(feature = "testing")]
//! Statements of the plugin itself, sharing, other plugins and the parts of the
//! page, all against the test support.

use std::path::Path;

use acloud::http::Method;
use acloud::pages::{Answer, Presentation, data, done};
use acloud::prelude::*;
use acloud::serde_json::json;
use acloud::shell::AgendaEntry;
use acloud::testing::TestApp;
use acloud::{ErrorKind, db, directory, people, profiles};

#[acloud::resource("view", "edit", "share")]
#[derive(Table)]
pub struct Note {
    id: Id,
    title: String,
    done: bool,
}

#[derive(Table)]
pub struct Project {
    id: Id,
    name: String,
}

fn add(title: &str, done: bool) -> Result<Note> {
    Note::insert(NewNote {
        title: title.to_owned(),
        done,
    })
}

#[acloud::view]
struct Board {
    seen_by: Option<String>,
}

#[acloud::pages]
mod screens {
    use acloud::pages::{Answer, Presentation, data, done, files, show, visitor};
    use acloud::prelude::*;

    use super::Board;

    #[get("/board", read_only)]
    fn board() -> Result<Answer> {
        let page = show(&Board { seen_by: visitor() })?;
        let about = acloud::Subject::new("board", 1);
        Ok(page.watch(about, &["seen_by"]))
    }

    #[post("/cover")]
    fn cover() -> Result<Answer> {
        let sent = files();
        let Some(cover) = sent.first() else {
            return Ok(done());
        };
        cover.keep()?;
        let page = show(&Board { seen_by: None })?;
        Ok(page.file("cover", cover, Presentation::Thumbnail))
    }

    #[post("/count", read_only)]
    fn count() -> Result<Answer> {
        data(&super::Note::query().count()?)
    }
}

#[acloud::shell]
mod frame {
    use acloud::prelude::*;
    use acloud::shell::AgendaEntry;

    #[badge]
    fn open() -> Result<u32> {
        let open: Option<(i64,)> =
            acloud::db::statement(r#"SELECT count(*) FROM "note" WHERE NOT "done""#).one()?;
        Ok(open.map_or(0, |(count,)| count as u32))
    }

    #[agenda]
    fn today(start: Timestamp, _end: Timestamp, _limit: u32) -> Result<Vec<AgendaEntry>> {
        Ok(vec![AgendaEntry {
            about: acloud::Subject::new("note", 1),
            title: "Due".to_owned(),
            detail: String::new(),
            path: "/".to_owned(),
            starts_at: Some(start),
        }])
    }
}

fn app() -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))
}

const COUNTED: &str = r#"
WITH "open" AS (SELECT "project", count(*) AS "open" FROM "note" WHERE "done" = $1 GROUP BY "project")
SELECT p."name", o."open" FROM "project" p JOIN "open" o ON o."project" = p."id""#;

#[test]
fn own_statements_join_count_search_and_change() -> Result<()> {
    let mut app = app()?;
    app.run(|| {
        let project = Project::insert(NewProject {
            name: "Home".to_owned(),
        })?;
        add("buy green milk", false)?;
        let changed = db::statement(r#"UPDATE "note" SET "project" = $1"#)
            .bind(project.id)
            .execute()?;
        assert_eq!(changed, 1);

        let counted: Vec<(String, i64)> = db::statement(COUNTED).bind(false).rows()?;
        assert_eq!(counted, [("Home".to_owned(), 1)]);

        let found: Vec<Note> = db::statement(
            r#"SELECT "id", "title", "done" FROM "note"
               WHERE "title" ILIKE concat('%', $1, '%')"#,
        )
        .bind("milk".to_owned())
        .rows()?;
        assert_eq!(found[0].title, "buy green milk");

        let wrong = db::statement(r#"SELECT "title" FROM "note""#).rows::<(i64,)>();
        assert!(wrong.is_err());
        Ok(())
    })
}

#[test]
fn a_statement_that_changes_is_undone_with_the_request() -> Result<()> {
    let mut app = app()?;
    app.run(|| add("x", false))?;

    let failed: Result<()> = app.run(|| {
        db::statement(r#"DELETE FROM "note""#).execute()?;
        Err(Error::invalid("no"))
    });

    assert!(failed.is_err());
    assert_eq!(app.run(|| Note::query().count())?, 1);
    Ok(())
}

#[test]
fn sharing_answers_from_owners_shares_and_groups() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().add_group("team", "Team", &["3"]);
    let id = app.run(|| {
        let note = add("x", false)?;
        note.resource().register()?;
        add("hidden", false)?;
        note.resource()
            .share(&Grantee::Group("team".to_owned()), &["view"])?;
        Ok(note.id)
    })?;

    app.sign_in("3", "Grace");

    app.run(|| {
        let visible = Note::query().allowed_to("view")?.all()?;
        assert_eq!(visible.len(), 1);
        let thing = Note::item(id);
        assert!(thing.can("view")?);
        assert!(!thing.can("edit")?);
        assert!(thing.shares().is_err());
        let asked = ["1".to_owned(), "3".to_owned(), "4".to_owned()];
        assert_eq!(thing.who_may("view", &asked)?, ["1", "3"]);
        Ok(())
    })
}

mod contacts {
    pub fn notify(notes: &[i64]) -> acloud::Result<u32> {
        let stand_in = acloud::peer::stand_in("contacts::notify", || (notes.to_vec(),));
        if let Some(answer) = stand_in {
            return answer;
        }
        acloud::peer::call("contacts::notify", || Ok(0))
    }
}

#[test]
fn another_plugin_is_stood_in_for() -> Result<()> {
    let mut app = app()?;
    let missing = app.run(|| contacts::notify(&[1]));
    assert_eq!(missing.err().map(|e| e.kind().status()), Some(503));

    app.stand_ins()
        .peer("contacts::notify", |(notes,): (Vec<i64>,)| {
            Ok(notes.len() as u32)
        });
    assert_eq!(app.run(|| contacts::notify(&[1, 2]))?, 2);

    app.stand_ins().peer("contacts::notify", |(): ()| Ok(1_u32));
    assert!(app.run(|| contacts::notify(&[1])).is_err());
    Ok(())
}

#[test]
fn a_plugin_is_installed_once_a_test_stands_in_for_it() -> Result<()> {
    let mut app = app()?;
    let mut ask = |plugin| app.run(|| acloud::peer::is_installed(plugin));
    assert!(!ask("contacts")?);

    app.stand_ins()
        .peer("contacts::notify", |_: (Vec<i64>,)| Ok(1_u32));

    let mut ask = |plugin| app.run(|| acloud::peer::is_installed(plugin));
    assert!(ask("contacts")?);
    assert!(!ask("contact")?);
    Ok(())
}

#[test]
fn the_address_of_the_cloud_is_the_one_set_now() -> Result<()> {
    let mut app = app()?;
    assert_eq!(
        app.run(acloud::cloud_address)?,
        "https://cloud.example.test"
    );

    app.set_cloud_address("https://cloud.example.com");

    assert_eq!(app.run(acloud::cloud_address)?, "https://cloud.example.com");
    Ok(())
}

#[test]
fn pages_take_files_show_them_and_watch() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().visitor = Some("v1".to_owned());

    let shown = app.visit(Method::Get, "/board", &());
    let Answer::Page(screen) = shown else {
        panic!("{shown:?}");
    };
    assert_eq!(screen.props, r#"{"seen_by":"v1"}"#);
    assert_eq!(screen.watch[0].about.kind, "board");

    assert_eq!(app.visit(Method::Post, "/cover", &()), done());
    let sent = app.stand_ins().attach("a.png", "image/png", b"png");
    let shown = app.visit(Method::Post, "/cover", &());
    let Answer::Page(screen) = shown else {
        panic!("{shown:?}");
    };
    assert_eq!(
        screen.files[0].source,
        acloud::pages::FileSource::Blob(sent.id.clone())
    );
    assert_eq!(screen.files[0].presentation, Presentation::Thumbnail);
    assert_eq!(app.stand_ins().blob(&sent.id).map(|b| b.1), Some(true));
    let counted = app.visit(Method::Post, "/count", &json!({}));
    assert_eq!(counted, data(&0)?);
    Ok(())
}

#[test]
fn the_frame_asks_for_a_number_and_an_agenda() -> Result<()> {
    let mut app = app()?;
    app.run(|| add("x", false))?;

    assert_eq!(app.badge()?, 1);
    let start = Timestamp::from_unix_seconds(0);
    let listed: Vec<AgendaEntry> = app.agenda(start, start)?;
    assert_eq!(listed[0].starts_at, Some(start));
    Ok(())
}

#[test]
#[cfg(feature = "drafts")]
fn documents_are_rendered() -> Result<()> {
    use acloud::render::{self, Format};

    let mut app = app()?;

    app.run(|| {
        let text = json!({ "type": "doc" });
        let document = render::document("report", &text, &[], Format::Pdf)?;
        assert_eq!(document.name, "report.pdf");
        assert_eq!(document.bytes()?, br#"{"type":"doc"}"#);
        Ok(())
    })
}

#[test]
fn names_are_looked_up() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().add_person("3", "Grace Hopper");

    app.run(|| {
        let known =
            directory::lookup(&[Grantee::User("3".to_owned()), Grantee::User("9".to_owned())])?;
        assert_eq!(known.len(), 1);
        assert_eq!(people(&["3".to_owned()])?[0].name, "Grace Hopper");
        Ok(())
    })
}

#[test]
fn accounts_and_addresses_name_only_people_who_are_known() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().add_person("3", "Grace Hopper");
    app.stand_ins().name_account("3", "grace");
    app.stand_ins().confirm_address("3", "grace@example.org");
    app.stand_ins().name_account("1", "anna");

    app.run(|| {
        assert_eq!(me()?.account.as_deref(), Some("anna"));
        let accounts = directory::accounts(&["3", "9", "1"])?;
        assert_eq!(accounts, [Some("grace".into()), None, Some("anna".into())]);

        let asked = [
            "mailto:Grace@example.org",
            "nobody@example.org",
            "GRACE",
            "mailto:grace",
            "anna",
        ];
        let found = directory::by_address(&asked)?.into_iter();
        let ids: Vec<_> = found.map(|one| one.map(|party| party.id)).collect();
        let known = |id: &str| Some(id.to_owned());
        assert_eq!(ids, [known("3"), None, known("3"), None, known("1")]);
        Ok(())
    })
}

#[test]
fn the_time_zones_of_known_people_come_in_the_order_asked() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().add_person("3", "Grace Hopper");
    app.stand_ins().set_time_zone("3", "Asia/Tokyo");
    app.stand_ins().set_time_zone("9", "Europe/Berlin");

    app.run(|| {
        let zones = directory::time_zones(&["1", "9", "3"])?;
        assert_eq!(zones, [None, None, Some("Asia/Tokyo".to_owned())]);
        assert_eq!(me()?.time_zone, None);
        Ok(())
    })?;
    app.stand_ins().set_time_zone("1", "Europe/Berlin");
    app.run(|| {
        assert_eq!(me()?.time_zone.as_deref(), Some("Europe/Berlin"));
        Ok(())
    })
}

fn titles(app: &mut TestApp, ids: &[&str]) -> Result<Vec<Option<String>>> {
    app.run(|| {
        let found = directory::positions(ids)?.into_iter();
        Ok(found.map(|one| one.map(|held| held.title)).collect())
    })
}

#[test]
fn job_titles_of_known_people_come_in_the_order_asked() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().add_person("3", "Grace Hopper");
    app.stand_ins().set_position("3", "Admiral", "Navy");
    app.stand_ins().set_position("9", "Ghost", "");

    let found = titles(&mut app, &["9", "3", "1"])?;

    let known = |title: &str| Some(title.to_owned());
    assert_eq!(found, [None, known("Admiral"), known("")]);
    Ok(())
}

#[test]
fn only_an_administrator_changes_what_single_sign_on_does_not_deliver() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().add_person("3", "Grace Hopper");
    app.stand_ins().set_position("3", "Admiral", "Navy");
    let promote = |app: &mut TestApp, who: &str, title: &str| {
        let saved = app.run(|| profiles::change(who).title(title).save());
        saved.map_err(|error| error.kind())
    };

    assert_eq!(promote(&mut app, "3", "Boss"), Err(ErrorKind::Denied));
    app.stand_ins().make_administrator("1");
    assert_eq!(promote(&mut app, "3", " Rear\nadmiral "), Ok(()));
    assert_eq!(promote(&mut app, "9", "Boss"), Err(ErrorKind::NotFound));
    let long = "x".repeat(101);
    assert_eq!(promote(&mut app, "3", &long), Err(ErrorKind::Invalid));
    let held = app.stand_ins().position("3");
    assert_eq!((&*held.title, &*held.department), ("Rear admiral", "Navy"));

    app.stand_ins().deliver_position("3", true, false);
    assert_eq!(promote(&mut app, "3", "Boss"), Err(ErrorKind::Invalid));
    app.run(|| {
        let free = profiles::changeable(&["3", "9"])?;
        let free: Vec<_> = free
            .into_iter()
            .map(|one| one.map(|one| (one.title, one.department)))
            .collect();
        assert_eq!(free, [Some((false, true)), None]);
        profiles::change("3").department("Research").save()
    })?;
    let late = app.run(|| {
        add("Promoted", false)?;
        profiles::change("3").department("").save()
    });
    let told = late.expect_err("changes are unsaved");
    assert!(told.detail().is_some_and(|text| text.contains("db::save")));
    assert_eq!(app.stand_ins().position("3").department, "Research");
    Ok(())
}

fn count(app: &mut TestApp, group: &str) -> std::result::Result<usize, u16> {
    let found = app.run(|| directory::members(group, None, 10));
    found
        .map(|people| people.len())
        .map_err(|error| error.kind().status())
}

#[test]
fn the_people_in_a_group_come_in_pages_and_who_left_is_missing() -> Result<()> {
    let mut app = app()?;
    app.stand_ins().add_person("10", "Grace Hopper");
    app.stand_ins().add_person("9", "Rosa Falk");
    app.stand_ins().add_group("4", "Pilots", &["10", "9", "1"]);
    let mut ask = |group: &str, after: Option<&str>, limit| {
        app.run(|| {
            let found = directory::members(group, after, limit)?.into_iter();
            Ok(found.map(|person| person.id).collect::<Vec<_>>())
        })
    };

    assert_eq!(ask("4", None, 10)?, ["1", "9", "10"]);
    assert_eq!(ask("4", None, 2)?, ["1", "9"]);
    assert_eq!(ask("4", Some("9"), 2)?, ["10"]);

    app.stand_ins().set_members("4", &["9"]);
    assert_eq!(
        (count(&mut app, "4"), count(&mut app, "5")),
        (Err(403), Err(403))
    );
    app.stand_ins().make_administrator("1");
    assert_eq!(
        (count(&mut app, "4"), count(&mut app, "5")),
        (Ok(1), Err(404))
    );
    Ok(())
}

#[test]
fn a_visit_takes_twenty_files_and_only_one_that_sends() -> Result<()> {
    let mut app = app()?;
    let attach = |app: &mut TestApp, count: usize| {
        for _ in 0..count {
            app.stand_ins().attach("a.png", "image/png", b"png");
        }
    };

    attach(&mut app, 1);
    let looked = app.visit(Method::Get, "/board", &json!({}));
    let sent = app.visit(Method::Post, "/cover", &json!({}));
    attach(&mut app, 21);
    let refused = app.visit(Method::Post, "/cover", &json!({}));

    assert!(matches!(looked, Answer::Page(_)));
    assert!(matches!(sent, Answer::Page(screen) if screen.files.len() == 1));
    assert!(matches!(refused, Answer::Invalid(_)), "{refused:?}");
    Ok(())
}

#[test]
fn the_language_of_the_person_is_what_the_test_says() -> Result<()> {
    let mut app = app()?;
    assert_eq!(app.run(acloud::me)?.language, None);

    app.set_language("de");
    assert_eq!(app.run(acloud::me)?.language.as_deref(), Some("de"));

    app.sign_in("7", "Ada");
    assert_eq!(app.run(acloud::me)?.language, None);
    Ok(())
}
