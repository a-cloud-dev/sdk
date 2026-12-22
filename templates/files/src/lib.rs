use acloud::prelude::*;

#[derive(Table)]
pub struct Document {
    pub id: Id,
    pub title: String,
    pub file: String,
}

#[acloud::view]
pub struct Documents {
    pub documents: Vec<Document>,
}

#[acloud::pages]
mod screens {
    use acloud::blobs;
    use acloud::pages::{Answer, Presentation, files, invalid, redirect, show};
    use acloud::prelude::*;

    use super::{Document, Documents, NewDocument};

    #[data]
    struct Titled {
        title: String,
    }

    #[get("/", read_only)]
    fn documents() -> Result<Answer> {
        let documents = Document::query().order_by("title").all()?;
        let stored = documents
            .iter()
            .map(|document| blobs::get(&document.file))
            .collect::<Result<Vec<_>>>()?;
        let page = show(&Documents { documents })?;
        Ok(stored.iter().fold(page, |page, blob| {
            page.file(&blob.id, blob, Presentation::Download)
        }))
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
