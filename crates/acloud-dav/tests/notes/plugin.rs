use acloud::db::statement;
use acloud::http::Response;
use acloud::prelude::*;
use acloud::serve::Served;
use acloud_dav::{Answer, Dav, Entry, File, Refusal, Saved, Tree, When};

#[derive(Table)]
#[table(unique(person, name))]
pub struct Note {
    pub id: Id,
    pub person: String,
    pub name: String,
    pub etag: String,
    pub text: String,
}

#[acloud::serve]
fn serve(request: Served) -> Result<Response> {
    Ok(Dav::new("/remote.php/dav/notes/").answer(request, &Notes))
}

struct Notes;

impl Tree for Notes {
    fn folder(&self, path: &[&str]) -> Answer<Entry> {
        match path {
            [] => Ok(Entry::folder("Notes")),
            _ => Err(Refusal::not_found()),
        }
    }

    fn children(&self, _path: &[&str]) -> Answer<Vec<Entry>> {
        let notes = Note::query()
            .filter(Note::PERSON.eq(me()?.id))
            .order_by("name")
            .all()?;
        Ok(notes.iter().map(entry).collect())
    }

    fn get(&self, path: &[&str]) -> Answer<File> {
        let note = one(path)?.ok_or_else(Refusal::not_found)?;
        Ok(File::new("text/plain", note.etag, note.text))
    }

    fn put(&self, path: &[&str], body: &[u8], when: When) -> Answer<Saved> {
        let [name] = path else {
            return Err(Refusal::forbidden("Notes lie directly in the folder"));
        };
        let text = String::from_utf8_lossy(body).into_owned();
        let etag = Uuid::random().to_string();
        let held = one(path)?;
        check(held.as_ref(), &when)?;
        if held.is_some() {
            statement(
                r#"UPDATE "note" SET "text" = $3, "etag" = $4 WHERE "person" = $1 AND "name" = $2"#,
            )
            .bind(me()?.id)
            .bind((*name).to_owned())
            .bind(text)
            .bind(etag.clone())
            .execute()?;
            return Ok(Saved::replaced(etag));
        }
        Note::insert(NewNote {
            person: me()?.id,
            name: (*name).to_owned(),
            etag: etag.clone(),
            text,
        })?;
        Ok(Saved::created(etag))
    }

    fn delete(&self, path: &[&str], when: When) -> Answer<()> {
        let note = one(path)?.ok_or_else(Refusal::not_found)?;
        check(Some(&note), &when)?;
        Note::delete(note.id)?;
        Ok(())
    }
}

fn entry(note: &Note) -> Entry {
    Entry::file(&note.name, &note.etag, "text/plain", note.text.len() as u64)
}

/// The note of the person at this path.
fn one(path: &[&str]) -> Answer<Option<Note>> {
    let [name] = path else {
        return Ok(None);
    };
    Ok(Note::query()
        .filter(Note::PERSON.eq(me()?.id))
        .filter(Note::NAME.eq((*name).to_owned()))
        .first()?)
}

fn check(held: Option<&Note>, when: &When) -> Answer<()> {
    let holds = match when {
        When::Always => true,
        When::Absent => held.is_none(),
        When::Present => held.is_some(),
        When::Unchanged(etag) => held.is_some_and(|note| note.etag == *etag),
    };
    if holds {
        return Ok(());
    }
    Err(Refusal::precondition("The note was changed meanwhile"))
}
