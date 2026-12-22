use acloud::prelude::*;

#[derive(Table)]
pub struct Note {
    pub id: Id,
    pub title: String,
    pub done: bool,
}

#[get("/notes", read_only)]
fn list(page: Page) -> Result<Json<Vec<Note>>> {
    Note::query().order_by("title").page(page).json()
}

#[get("/notes/{id}", read_only)]
fn show(id: Id) -> Result<Json<Note>> {
    Note::get(id).map(Json)
}

#[post("/notes")]
fn create(input: Json<NewNote>) -> Result<Json<Note>> {
    Note::insert(input).map(Json)
}
