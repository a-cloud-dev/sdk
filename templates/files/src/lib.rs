use acloud::prelude::*;

#[derive(Table)]
pub struct Document {
    pub id: Id,
    pub title: String,
    pub file: String,
    pub name: String,
}

#[acloud::view]
pub struct Documents {
    pub documents: Vec<Document>,
}

#[acloud::view]
pub struct Details {
    pub document: Document,
}

#[acloud::pages]
mod screens {
    use acloud::blobs;
    use acloud::pages::{Answer, Presentation, files, invalid, redirect, show};
    use acloud::prelude::*;

    use super::{Details, Document, Documents, NewDocument};

    #[data]
    struct Titled {
        title: String,
    }

    #[get("/", read_only)]
    fn documents() -> Result<Answer> {
        show(&Documents {
            documents: Document::query().order_by("title").all()?,
        })
    }

    #[get("/{id}", read_only)]
    fn details(id: Id) -> Result<Answer> {
        let document = Document::get(id)?;
        let file = blobs::get(&document.file)?;
        Ok(show(&Details { document })?.file(&file.id, &file, Presentation::Download))
    }

    #[post("/")]
    fn add(input: Json<Titled>) -> Result<Answer> {
        let Some(file) = files().into_iter().next() else {
            return Ok(invalid("files", "choose a file"));
        };
        file.keep()?;
        Document::insert(NewDocument {
            title: input.title.clone(),
            file: file.id,
            name: file.name,
        })?;
        Ok(redirect("/"))
    }

    #[delete("/{id}")]
    fn remove(id: Id) -> Result<Answer> {
        blobs::release(&Document::get(id)?.file)?;
        Document::delete(id)?;
        Ok(redirect("/"))
    }
}
