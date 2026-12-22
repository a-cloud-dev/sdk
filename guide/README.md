# Your first plugin

A plugin adds something to a.cloud. You write Rust. This takes about 15 minutes.

You need Rust and Docker.

```sh
rustup target add wasm32-unknown-unknown
cargo install --path crates/acloud-cli
```

## Start

```sh
acloud new notes
cd notes
acloud dev
```

`acloud dev` starts an a.cloud and its database for this plugin, reachable only from your computer, and installs the plugin in it. It prints the address, and the file that holds the password of its administrator `admin`. Every time you save, the plugin is built again and replaced within a few seconds. If it does not build, you see the first mistake and the last working version keeps running.

Stop with Ctrl-C. Everything in that a.cloud is kept for the next time; `acloud dev --fresh` starts empty.

The a.cloud that `acloud dev` starts is the image `ghcr.io/a-cloud-dev/a.cloud:0.6.0`. **It is not published yet.** Until it is, use one you run on this computer with `acloud dev --server http://127.0.0.1:<port>`, or, if you work on a.cloud itself, `acloud dev --binary <path to the acloud program>`. With `--server` you sign in once as an administrator; the sign-in is remembered, the password is not.

## Test

Open a second terminal in the plugin folder.

```sh
acloud test
```

The tests use a real PostgreSQL. `acloud test` starts one with Docker and keeps it for the next run. To use your own instead, set `DATABASE_URL`, for example `DATABASE_URL=postgres://user@localhost/postgres`.

You now have a plugin with one table, two routes and one test.
Name and version are in `Cargo.toml`. What people see is in `listing.toml`,
see [Your page in the catalog](listing.md).

## A table

Give each note a due date. Add the field `due`. Put this in `src/lib.rs`.

```rust file=notes/src/lib.rs
use acloud::prelude::*;

#[derive(Table)]
pub struct Note {
    pub id: Id,
    pub title: String,
    pub done: bool,
    pub due: Option<String>,
}

#[get("/notes", read_only)]
fn list(page: Page) -> Result<Json<Vec<Note>>> {
    Note::query().order_by("title").page(page).json()
}

#[post("/notes")]
fn create(input: Json<NewNote>) -> Result<Json<Note>> {
    Note::insert(input).map(Json)
}
```

The database needs to learn about the field. `acloud` writes the change for you.

```sh
acloud migrate add_due
```

Open the new file in `migrations`. It is SQL. You may edit it.
A change that would lose data needs `acloud migrate --allow-data-loss`.

## Your own API

Routes read values from the address, from the query and from a JSON body.
`me()` is the person who asks. A setting can be changed by the administrator.

```rust file=notes/src/lib.rs
use acloud::prelude::*;

#[derive(Table)]
pub struct Note {
    pub id: Id,
    pub title: String,
    pub done: bool,
    pub due: Option<String>,
}

#[derive(Settings)]
struct Options {
    #[setting(default = "My notes")]
    heading: String,
}

#[data]
struct Filter {
    done: Option<bool>,
}

#[data]
struct Overview {
    heading: String,
    owner: String,
    open: i64,
}

#[get("/notes", read_only)]
fn list(filter: Query<Filter>, page: Page) -> Result<Json<Vec<Note>>> {
    let mut query = Note::query();
    if let Some(done) = filter.done {
        query = query.filter(Note::DONE.eq(done));
    }
    query.order_by("title").page(page).json()
}

#[post("/notes")]
fn create(input: Json<NewNote>) -> Result<Json<Note>> {
    if input.title.is_empty() {
        return Err(Error::invalid("a note needs a title"));
    }
    Note::insert(input).map(Json)
}

#[patch("/notes/{id}/done")]
fn finish(id: Id) -> Result<Json<Note>> {
    let note = Note::get(id)?;
    Note { done: true, ..note }.update().map(Json)
}

#[get("/overview", read_only)]
fn overview() -> Result<Json<Overview>> {
    Ok(Json(Overview {
        heading: Options::load()?.heading,
        owner: me()?.name,
        open: Note::query().filter(Note::DONE.eq(false)).count()?,
    }))
}
```

All changes of one request are kept together. If your function returns an error,
none of them are kept. A route marked `read_only` cannot change anything.

Test it the way a browser would use it. Put this in `tests/plugin.rs`.

```rust file=notes/tests/plugin.rs
use acloud::serde_json::json;
use acloud::testing::TestApp;
use notes as _;

#[test]
fn a_finished_note_is_no_longer_open() -> acloud::Result<()> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    app.sign_in("7", "Ada");

    let created = app.post("/notes", &json!({ "title": "Milk" })).json()?;
    app.patch(&format!("/notes/{}/done", created["id"]), &json!(null));
    let overview = app.get("/overview").json()?;

    assert_eq!(overview["open"], 0);
    assert_eq!(overview["owner"], "Ada");
    Ok(())
}
```

```sh
acloud test
```

## Call another plugin

Make a second plugin that keeps reminders.

```sh
cd ..
acloud new contacts
```

Functions inside an `export` module can be called by other plugins.
Put this in `src/lib.rs` of `contacts`.

```rust file=contacts/src/lib.rs
use acloud::prelude::*;

#[derive(Table)]
pub struct Note {
    pub id: Id,
    pub title: String,
    pub done: bool,
}

#[derive(Table)]
pub struct Reminder {
    pub id: Id,
    pub note: i64,
    pub person: String,
}

#[get("/notes", read_only)]
fn list(page: Page) -> Result<Json<Vec<Note>>> {
    Note::query().order_by("title").page(page).json()
}

#[post("/notes")]
fn create(input: Json<NewNote>) -> Result<Json<Note>> {
    Note::insert(input).map(Json)
}

#[acloud::export(version = "1.0.0")]
pub mod api {
    use acloud::prelude::*;

    use super::{NewReminder, Reminder};

    pub fn notify(notes: Vec<Id>, person: String) -> Result<()> {
        for note in notes {
            Reminder::insert(NewReminder {
                note: note.get(),
                person: person.clone(),
            })?;
        }
        Ok(())
    }
}
```

```sh
cd contacts
acloud migrate add_reminders
acloud package
cd ../notes
acloud add contacts
```

`acloud add` wrote `src/contacts.rs`. It added `mod contacts;` to your code.
`contacts::notify` now works like your own function. Put this in `src/lib.rs` of `notes`.

```rust file=notes/src/lib.rs
mod contacts;

use acloud::prelude::*;

#[derive(Table)]
pub struct Note {
    pub id: Id,
    pub title: String,
    pub done: bool,
    pub due: Option<String>,
}

#[derive(Settings)]
struct Options {
    #[setting(default = "My notes")]
    heading: String,
}

#[data]
struct Filter {
    done: Option<bool>,
}

#[data]
struct Overview {
    heading: String,
    owner: String,
    open: i64,
}

#[get("/notes", read_only)]
fn list(filter: Query<Filter>, page: Page) -> Result<Json<Vec<Note>>> {
    let mut query = Note::query();
    if let Some(done) = filter.done {
        query = query.filter(Note::DONE.eq(done));
    }
    query.order_by("title").page(page).json()
}

#[post("/notes")]
fn create(input: Json<NewNote>) -> Result<Json<Note>> {
    if input.title.is_empty() {
        return Err(Error::invalid("a note needs a title"));
    }
    Note::insert(input).map(Json)
}

#[patch("/notes/{id}/done")]
fn finish(id: Id) -> Result<Json<Note>> {
    let note = Note::get(id)?;
    Note { done: true, ..note }.update().map(Json)
}

#[get("/overview", read_only)]
fn overview() -> Result<Json<Overview>> {
    Ok(Json(Overview {
        heading: Options::load()?.heading,
        owner: me()?.name,
        open: Note::query().filter(Note::DONE.eq(false)).count()?,
    }))
}

#[post("/remind")]
fn remind() -> Result<()> {
    let open = Note::query().filter(Note::DONE.eq(false)).all()?;
    contacts::notify(open.iter().map(|note| note.id), &me()?.id)
}
```

`notify` takes a list. Every call to another plugin takes time. One call with a
list is much cheaper than one call for each note.

Call other plugins before your first change. If you have to change something
first, call `acloud::db::save()` in between. Saved changes stay, even if the call
fails.

Local tests cannot call another plugin. Such a call answers with an error there.

## Finish

Your plugins are signed with a key that is yours alone. It is kept in your settings folder, never in a plugin. Show the public half with `acloud keys`, and keep a copy of the private file: without it you cannot publish new versions.

```sh
acloud test
acloud keys
acloud package
acloud publish --to ../published --url https://plugins.example.com/
```

`acloud package` writes one signed file to `target/acloud`, which you can hand to an administrator. `acloud publish` checks the plugin and adds it to a folder. Serve that folder with any web server under the address you gave; administrators add `<address>index.json` and your public key as a source. The address is only needed the first time.

A published version never changes. For the next one raise the version in `Cargo.toml` and describe it in `listing.toml`. Migrations that were published stay as they are.
