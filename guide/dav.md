# A DAV server of your own

Programs such as file managers, phones and editors read and write over WebDAV,
CalDAV and CardDAV. The crate `acloud-dav` speaks these protocols; your plugin
only says what its folders and files are. Declare the path in the manifest with
`[[serves]]`, add the crate beside `acloud`, and implement `Tree`.

This is a server of plain text notes, one folder per person at
`/remote.php/dav/notes/<account>/`:

```rust,ignore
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
```

## What the crate does

It checks the account in the address, encodes and decodes names, answers
`OPTIONS`, `PROPFIND` with depth 0 and 1 and the standard properties, sends large
answers in parts, writes the error bodies, limits the size and depth of
questions and reads `If-Match`, `If-None-Match` and `If` into `When`.

## What you may add

| Method of `Tree` | For |
|---|---|
| `several` | reading many named files with one query |
| `values` | properties that cost a query or are large, left by `Entry::later` |
| `changes` | synchronising a folder that says `Entry::synced` |
| `report` | searches of your protocol |
| `change`, `make` | `PROPPATCH`, `MKCOL` and `MKCALENDAR` |
| `transfer`, `post` | `COPY`, `MOVE` and `POST` |

Who may not see a thing gets `Refusal::not_found()`; who may see it but not
write it gets `Refusal::forbidden(..)`.

The module `lines` reads and writes the line format of iCalendar and vCard. A
line you do not change is written back byte for byte.
