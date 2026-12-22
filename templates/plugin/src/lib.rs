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

#[post("/notes")]
fn create(input: Json<NewNote>) -> Result<Json<Note>> {
    Note::insert(input).map(Json)
}

#[acloud::view]
pub struct Notes {
    pub notes: Vec<Note>,
}

#[acloud::pages]
mod screens {
    use acloud::pages::{Answer, redirect, show};
    use acloud::prelude::*;

    use super::{NewNote, Note, Notes};

    #[get("/", read_only)]
    fn notes() -> Result<Answer> {
        show(&Notes {
            notes: Note::query().order_by("title").all()?,
        })
    }

    #[post("/")]
    fn add(input: Json<NewNote>) -> Result<Answer> {
        Note::insert(input)?;
        Ok(redirect("/"))
    }

    #[post("/{id}/done")]
    fn tick(id: Id) -> Result<Answer> {
        let note = Note::get(id)?;
        Note {
            done: !note.done,
            ..note
        }
        .update()?;
        Ok(redirect("/"))
    }
}
