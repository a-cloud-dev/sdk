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
```

## Two programs at once

A phone and a laptop may write the same file at the same moment. Both read the
same etag and both pass `when.holds`, so a change that is written afterwards
loses one of them. Name the etag you read in the statement that writes, as above,
and answer `Refusal::precondition` when no row was found. Locking the row before
you read it does the same.

A request body is bytes. Refuse what you cannot keep as it is; do not turn it
into text by replacing characters.

One database answer holds at most 5,000 rows and 512 KiB. A listing therefore selects what it
shows, here the length of a text and not the text; where even that grows too
large, read it page by page.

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
