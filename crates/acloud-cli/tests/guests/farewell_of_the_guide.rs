use acloud::events::platform;
use acloud::farewell::GivenTo;
use acloud::prelude::*;
use acloud::serde_json::json;
use acloud::testing::TestApp;
use contacts::Note;

fn two_notes() -> Result<TestApp> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    for (id, name) in [("7", "Rosa"), ("8", "Ben"), ("9", "Ida")] {
        app.stand_ins().add_person(id, name);
    }
    app.sign_in("7", "Rosa");
    for title in ["Mine", "Ours"] {
        app.post("/notes", &json!({ "title": title })).json()?;
    }
    app.run(|| {
        for id in [1, 2] {
            Note::item(id).register()?;
        }
        Note::item(2).share(&Grantee::User("8".to_owned()), &["view"])?;
        contacts::api::notify(vec![1.into(), 2.into()], "7".to_owned())
    })?;
    Ok(app)
}

fn left(app: &mut TestApp) -> Result<(Vec<String>, Vec<i64>)> {
    app.run(|| {
        let notes = Note::query().order_by("title").all()?;
        let reminders = acloud::db::statement(r#"SELECT "note" FROM "reminder" ORDER BY "note""#)
            .rows::<(i64,)>()?;
        Ok((
            notes.into_iter().map(|note| note.title).collect(),
            reminders.into_iter().map(|(note,)| note).collect(),
        ))
    })
}

#[test]
fn a_refused_hand_over_does_not_stop_the_rest() -> Result<()> {
    let mut app = two_notes()?;
    let chosen = GivenTo::Person("9".to_owned());
    app.stand_ins().remove_person("7", chosen);
    app.stand_ins().send_away("9");

    app.deliver(platform::PERSON_REMOVED, "7")?;

    let refusals = app.log().join("\n").matches("is not handed over").count();
    assert_eq!(refusals, 2);
    app.sign_in("8", "Ben");
    assert_eq!(left(&mut app)?.0, ["Mine", "Ours"]);
    Ok(())
}

#[test]
fn what_is_let_go_takes_its_rows_with_it() -> Result<()> {
    let mut app = two_notes()?;
    app.stand_ins().remove_person("7", GivenTo::Nobody);

    app.deliver(platform::PERSON_REMOVED, "7")?;

    app.sign_in("8", "Ben");
    assert_eq!(left(&mut app)?, (vec!["Ours".to_owned()], vec![2]));
    Ok(())
}

#[test]
fn an_administrator_decides_about_what_cannot_go_to_a_team_folder() -> Result<()> {
    let mut app = two_notes()?;
    let folder = GivenTo::TeamFolder("3".to_owned());
    app.stand_ins().remove_person("7", folder);
    app.deliver(platform::PERSON_REMOVED, "7")?;
    let waiting = app.stand_ins().left();
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].name, "Mine");

    app.hand_over_left("note", 1, "9")?;

    let of_ida = app.run(|| {
        let mine = r#"SELECT "note" FROM "reminder" WHERE "person" = '9'"#;
        acloud::db::statement(mine).rows::<(i64,)>()
    })?;
    assert_eq!(of_ida, [(1,)]);
    assert!(app.stand_ins().left().is_empty());
    Ok(())
}

#[test]
fn what_an_administrator_deletes_takes_its_rows_with_it() -> Result<()> {
    let mut app = two_notes()?;
    let folder = GivenTo::TeamFolder("3".to_owned());
    app.stand_ins().remove_person("7", folder);
    app.deliver(platform::PERSON_REMOVED, "7")?;

    app.delete_left("note", 1)?;

    app.sign_in("8", "Ben");
    assert_eq!(left(&mut app)?, (vec!["Ours".to_owned()], vec![2]));
    Ok(())
}
