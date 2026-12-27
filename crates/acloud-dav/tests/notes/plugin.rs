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
        let notes: Vec<(String, String, i32)> = statement(
            r#"SELECT "name", "etag", octet_length("text") FROM "note"
               WHERE "person" = $1 ORDER BY "name""#,
        )
        .bind(me()?.id)
        .rows()?;
        let entry = |(name, etag, length): &(String, String, i32)| {
            let length = u64::try_from(*length).unwrap_or_default();
            Entry::file(name, etag, "text/plain", length)
        };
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
        let text = std::str::from_utf8(body)
            .map_err(|_| Refusal::bad_request("A note is text"))?
            .to_owned();
        let etag = Uuid::random().to_string();
        let held = one(path)?;
        check(held.as_ref(), &when)?;
        let Some(note) = held else {
            let made = statement(
                r#"INSERT INTO "note" ("person", "name", "etag", "text")
                   VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING"#,
            )
            .bind(me()?.id)
            .bind((*name).to_owned())
            .bind(etag.clone())
            .bind(text)
            .execute()?;
            unchanged(made)?;
            return Ok(Saved::created(etag));
        };
        let changed = statement(
            r#"UPDATE "note" SET "text" = $3, "etag" = $4 WHERE "id" = $1 AND "etag" = $2"#,
        )
        .bind(note.id)
        .bind(note.etag)
        .bind(text)
        .bind(etag.clone())
        .execute()?;
        unchanged(changed)?;
        Ok(Saved::replaced(etag))
    }

    fn delete(&self, path: &[&str], when: When) -> Answer<()> {
        let held = one(path)?;
        check(held.as_ref(), &when)?;
        let note = held.ok_or_else(Refusal::not_found)?;
        let gone = statement(r#"DELETE FROM "note" WHERE "id" = $1 AND "etag" = $2"#)
            .bind(note.id)
            .bind(note.etag)
            .execute()?;
        unchanged(gone)
    }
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
    if when.holds(held.map(|note| note.etag.as_str())) {
        return Ok(());
    }
    unchanged(0)
}

/// Another program may write between reading a note and changing it, so every
/// statement names the etag that was read and says how many rows it found.
fn unchanged(rows: u64) -> Answer<()> {
    if rows == 1 {
        return Ok(());
    }
    Err(Refusal::precondition("The note was changed meanwhile"))
}
