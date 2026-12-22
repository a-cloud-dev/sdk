mod contacts;

use acloud::prelude::*;

#[derive(Table)]
pub struct Note {
    pub id: Id,
    pub title: String,
    pub done: bool,
}

#[post("/notes")]
fn create(input: Json<NewNote>) -> Result<Json<Note>> {
    let note = Note::insert(input)?;
    acloud::db::save()?;
    contacts::notify([note.id], &me()?.id)?;
    Ok(Json(note))
}

#[post("/unsaved")]
fn unsaved(input: Json<NewNote>) -> Result<Json<Note>> {
    let note = Note::insert(input)?;
    contacts::notify([note.id], &me()?.id)?;
    Ok(Json(note))
}

#[post("/refused")]
fn refused() -> Result<()> {
    contacts::notify([1], "")
}

#[get("/cards/{name}", read_only)]
fn cards(name: String) -> Result<Json<Vec<(i64, String, Option<String>, Vec<String>)>>> {
    let card = |id, name: &str, sort| contacts::Card {
        id,
        name: name.to_owned(),
        nickname: Some("Countess".to_owned()),
        tags: vec!["math".to_owned()],
        sort,
    };
    let sent = [card(1, &name, contacts::Sort::Person)];
    let extra = card(2, "friends", contacts::Sort::Group);
    let found = contacts::echo(&sent, Some(&extra))?;
    Ok(Json(
        found
            .into_iter()
            .map(|card| (card.id, card.name, card.nickname, card.tags))
            .collect(),
    ))
}
