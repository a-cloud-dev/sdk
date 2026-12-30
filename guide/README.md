# Your first plugin

A plugin adds something to a.cloud. You write Rust. This takes about 15 minutes.

You need:

- Rust, from https://rustup.rs
- PostgreSQL on this computer (its `initdb` and `pg_ctl`), or Docker
- Node 22.18 or newer, if your plugin has a page. Run `pnpm install` once in the `ui` folder of the SDK.

```sh
rustup target add wasm32-unknown-unknown
cargo install --path crates/acloud-cli
```

## Start

```sh
acloud-plugin new notes
cd notes
acloud-plugin dev
```

`acloud-plugin dev` starts an a.cloud and its database for this plugin, reachable only from your computer, and installs the plugin in it. It prints the address, and the file that holds the password of its administrator `admin`. Every time you save, the plugin is built again and replaced within a few seconds. If it does not build, you see the first mistake with its file and line, and the last working version keeps running.

Keep the page of your plugin open in a browser: it starts anew with every change by itself, so there is nothing to reload. Text you typed there and did not send is gone then.

`dev`, `build`, `check` and `test` compile for speed: incrementally and without link time
optimisation. `package` and `publish` use the release profile of your `Cargo.toml`.

The first start builds everything your plugin uses, which takes a minute or two. After that a change shows within seconds, and `dev` says when: `Running after 2.3 s`. If you changed a table, it asks you to run `acloud-plugin migrate` first.

The address it prints after that line is your page, `/apps/notes`, which you see after signing in there as `admin`; for a plugin without a page it is where your routes answer, `/plugins/notes/api`.

Stop with Ctrl-C. Everything in that a.cloud is kept for the next time; `acloud-plugin dev --fresh` starts empty.

The a.cloud that `acloud-plugin dev` starts is the image `ghcr.io/a-cloud-dev/a.cloud:0.8.1`, which runs in Docker. If you cannot pull it, use a program instead:

- An a.cloud program: `acloud-plugin dev --binary <path>`, or set `ACLOUD_BINARY` once. It runs on this computer with a PostgreSQL of its own for this plugin, without Docker.
- An a.cloud that already runs on this computer: `acloud-plugin dev --server http://127.0.0.1:<port>`. You sign in once as an administrator; the sign-in is remembered, the password is not.

## Test

Open a second terminal in the plugin folder.

```sh
acloud-plugin test
```

The tests use a real PostgreSQL. `acloud-plugin test` starts the one of this computer for this plugin, or one in Docker, and needs no setup. To use another, set `DATABASE_URL`, for example `DATABASE_URL=postgres://user@localhost/postgres`.

You now have a plugin with one table, two routes, a page and three tests.
Name and version are in `Cargo.toml`. What people see is in `listing.toml`,
see [Your page in the catalog](listing.md).

Tests can also play more than one part. `app.sign_in` changes who asks,
`app.set_language("de")` sets the language `me()` gives for that person, and
`app.session()` gives a second connection to open on another thread, for two
requests at the same time: another person signs in there and sees what was
shared before. Local tests stop a request at the same limits as the
server, and refuse the same SQL.

The server is stricter in a few places a local test does not know about:

- how much a plugin may keep in blobs and uploads
- how long and how much all requests together may use the database
- how often a person or a plugin may do something in a given time
- what an administrator has forbidden for a plugin or a person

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

The database needs to learn about the field. `acloud-plugin` writes the change for you.

```sh
acloud-plugin migrate add_due
```

Open the new file in `migrations`. It is SQL. You may edit it.
A change that would lose data needs `acloud-plugin migrate --allow-data-loss`.

To save many rows, use `Note::insert_all(rows)` with a list of `NewNote`. It
takes one call for up to 1,000 rows, where `insert` in a loop takes one per row,
and a request has 10,000.

You write no SQL for your tables. Mark a field with `#[unique]` or `#[index]`,
or `#[references(Project)]` for the id of another row. Deleting a row that others
refer to is refused; with `#[references(Project, on_delete = cascade)]` they are
deleted with it. For several fields, write
`#[table(unique(project, number), index(project, done))]` above the struct.
`acloud-plugin migrate` writes the changes.

## Your own API

Routes read values from the address, from the query and from a JSON body.
`me()` is the person who asks. A setting can be changed by the administrator,
who reads what you [write about it](outside.md#settings-of-the-administrator).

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
acloud-plugin test
```

## Call another plugin

Make a second plugin that keeps reminders.

```sh
cd ..
acloud-plugin new contacts
```

Functions inside an `export` module can be called by other plugins. This plugin
also shows the other things a plugin can do. Put it in `src/lib.rs` of `contacts`.

```rust file=contacts/src/lib.rs
use acloud::prelude::*;

#[acloud::resource("view", "edit", "share", live(read = "view", write = "edit"))]
#[derive(Table)]
pub struct Note {
    pub id: Id,
    pub title: String,
    pub done: bool,
}

/// A note was added.
#[event]
pub const NOTE_ADDED: Event<Note>;

#[derive(Table)]
pub struct Reminder {
    pub id: Id,
    pub note: i64,
    pub person: String,
    pub due: Option<Timestamp>,
    pub code: Option<Uuid>,
    pub labels: Option<Json<Vec<String>>>,
}

#[get("/notes", read_only)]
fn list(page: Page) -> Result<Json<Vec<Note>>> {
    Note::query().order_by("title").page(page).json()
}

#[post("/notes")]
fn create(input: Json<NewNote>) -> Result<Json<Note>> {
    let note = Note::insert(input)?;
    acloud::log::info!("note {} added", note.id);
    NOTE_ADDED.publish(&note)?;
    acloud::live::changed(&note)?;
    Ok(Json(note))
}

/// The note was changed outside of its room: open pages start again.
#[post("/notes/{id}/reset")]
fn reset(id: Id) -> Result<()> {
    Note::item(id).live().clear()
}

#[get("/mine", read_only)]
fn mine() -> Result<Json<Vec<Note>>> {
    Note::query().allowed_to("view")?.order_by("title").json()
}

#[post("/notes/{id}/later/{due}")]
fn later(id: Id, due: String) -> Result<()> {
    work::REMIND
        .at(due.parse()?)
        .key(id.to_string())
        .enqueue(&Due {
            note: id,
            person: me()?.id,
        })
}

#[data]
struct Due {
    note: Id,
    person: String,
}

#[acloud::jobs]
mod work {
    use acloud::notifications::Notification;
    use acloud::prelude::*;

    use super::{Due, Note};

    #[job]
    fn remind(due: Due) -> Result<()> {
        let note = Note::get(due.note)?;
        Notification::new("due", &note, "/")
            .argument("title", note.title.clone())
            .send(&[due.person])?;
        Ok(())
    }
}

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::ErrorKind;
    use acloud::farewell::{Decided, Farewell, GivenTo, Thing};
    use acloud::prelude::*;

    use super::Note;

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(gone: Farewell) -> Result<()> {
        let given_to = gone.given_to()?;
        for thing in gone.things()? {
            match &given_to {
                GivenTo::Person(to) => hand_over(&gone, &thing, to)?,
                GivenTo::TeamFolder(_) if thing.shares.is_empty() => {
                    let title = Note::get(thing.id.parse()?)?.title;
                    gone.leave(&thing, &title, None)?;
                }
                _ if thing.shares.is_empty() => {
                    gone.unregister(&thing)?;
                    delete_rows(&thing.kind, &thing.id)?;
                }
                _ => acloud::log::info!("{} stays with the others", thing.id),
            }
        }
        Ok(())
    }

    fn hand_over(gone: &Farewell, thing: &Thing, to: &str) -> Result<()> {
        match gone.hand_over(thing, to) {
            Err(why) if matches!(why.kind(), ErrorKind::Conflict | ErrorKind::Denied) => {
                acloud::log::warn!("{} is not handed over: {}", thing.id, why.message());
                Ok(())
            }
            done => done,
        }
    }

    #[on(platform::THING_HANDED_OVER)]
    fn handed_over(thing: Decided) -> Result<()> {
        if let Some(person) = thing.new_owner()? {
            acloud::db::statement(r#"UPDATE "reminder" SET "person" = $1 WHERE "note" = $2"#)
                .bind(person)
                .bind(thing.id().parse::<Id>()?)
                .execute()?;
        }
        Ok(())
    }

    #[on(platform::THING_DELETED)]
    fn deleted(thing: Decided) -> Result<()> {
        delete_rows(thing.kind(), thing.id())
    }

    fn delete_rows(kind: &str, id: &str) -> Result<()> {
        if kind != "note" {
            return Err(Error::internal(format!("nothing is deleted for a {kind}")));
        }
        let note: Id = id.parse()?;
        acloud::db::statement(r#"DELETE FROM "reminder" WHERE "note" = $1"#)
            .bind(note)
            .execute()?;
        Note::delete(note)?;
        Ok(())
    }
}

#[acloud::view]
struct Overview {
    notes: Vec<Note>,
}

#[acloud::pages]
mod screens {
    use acloud::pages::{Answer, invalid, redirect, show};
    use acloud::prelude::*;

    use super::{NewNote, Note, Overview};

    #[get("/", read_only)]
    fn overview() -> Result<Answer> {
        show(&Overview {
            notes: Note::query().order_by("title").all()?,
        })
    }

    #[post("/")]
    fn add(input: Json<NewNote>) -> Result<Answer> {
        if input.title.is_empty() {
            return Ok(invalid("title", "a note needs a title"));
        }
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

#[acloud::export(version = "1.0.0")]
pub mod api {
    use acloud::prelude::*;

    use super::{NewReminder, Reminder};

    pub fn notify(notes: Vec<Id>, person: String) -> Result<()> {
        for note in notes {
            Reminder::insert(NewReminder {
                note: note.get(),
                person: person.clone(),
                due: None,
                code: None,
                labels: None,
            })?;
        }
        Ok(())
    }
}
```

A notification reaches only people who can see what it is about: a kind with
`#[acloud::resource]`. Another kind is an error.
The notifications of a plugin are read by the administrator before anyone gets
one, so their words stand in `plugin.toml`, next to `Cargo.toml`:

```toml file=contacts/plugin.toml
[notifications.due]
en = "{title} is due"
de = "{title} ist fällig"
```

What happens here:

- Columns can be a time (`Timestamp`), an id (`Uuid`) or any value with serde,
  stored as JSON. `Timestamp::now()` and `Uuid::random()` make new ones.
- `acloud::log::info!` writes to the log. There are also `debug!`, `warn!` and
  `error!`.
- `acloud::live::changed(&note)` makes open pages load again. For many things in
  one call there is `live::changed_all(&[..])`.
- In an exported function, `acloud::caller()?` is the name of the plugin that
  calls, said by the server and not by the plugin. It is `None` for your own
  routes, jobs and events. Keep what belongs to a calling plugin under this name.
  In a test, `app.called_by("calendar")`.
- `#[acloud::resource(..)]` says what can be done with a note. `Note::item(id)`
  is one note, to share it and to ask who may do what. Whoever may not `view` a
  note holds no other action on it either; a kind without that action names the one
  that means seeing with `to_see = ".."`. So every share names that action: one
  without it gives nothing and is refused as invalid.
  `Note::item(id).people("view")` gives the ids of everyone who may see it, also in
  a job; `people_and_actions()` adds what each of them may do.
- `live(read = "view", write = "edit")` gives each note a room several people
  write in at once, see [Live rooms](pages.md#live-rooms).
  `Note::item(id).live()` has `read()`, `seed(..)`, `revert()` and `clear()`.
  A room whose rights come from other things takes a
  [guard](#rights-that-come-from-other-things).
- `allowed_to("view")` lists only the rows that were shared with the person.
  It asks the server once, however many rows there are.
- Events, jobs, notifications and live changes leave when the changes of the
  request are saved. If the request fails, none of them happen.
- A job gets a constant of its name, `work::REMIND`. With `.key(..)`, a second
  run replaces the first. A job may run twice, so it must cope with that. A job
  marked `#[job(every = "1h")]` or `#[job(daily = "03:00")]` also runs on its own.
- What an assistant plans is a job of its own, even under the same key. Planning
  again and `cancel` reach only the runs planned the same way: by the assistant,
  or by a person and your app. So after an assistant planned a reminder and the
  person moved it, two runs wait, and cancelling one leaves the other. Read in
  the handler what is due now, do nothing if it is no longer due or already done,
  and note that it is done in the same transaction.
- A page handler shows a view of your page by name, sends the person elsewhere or
  says which field is wrong. `Overview` is the view `Overview` of your page.

To send mail for a person there is `acloud::mail`, see [Mail](mail.md). What
assistants may do for a person is in
[Tools for assistants](tools.md). Your
app can [open files](opening.md) from Files, and
[something can begin in it](beginning.md) with what another app knows.

`directory::find` and `directory::lookup` give people and groups by name and by
id. `directory::accounts(&["7", "9"])` gives the names they sign in with, and
`me()?.account` your own person's. `directory::by_address(&["mailto:b@example.org",
"ben"])` finds whom an email address or account name belongs to, for example a
guest of a meeting or the sender of a message. Both answer in the order you asked,
with `None` for nobody and for people the person who asks may not see; you cannot
tell the two apart. Only confirmed email addresses count.
`directory::time_zones(&["7", "9"])` gives the time zones they keep, in the same way:
a reminder of a job is due on the day it is for them, not for the server. A job gets
the zones of people who own or were given something of yours. `me()?.time_zone` is your
own person's, `None` until they or their browser have said it.
`directory::positions(&["7", "9"])` gives their job titles and departments, as the
administrators or single sign-on keep them; both can be empty.
`directory::members("4", None, 200)` gives the people in a group, page by page, to
whoever is in it and to administrators; who left is missing at once. A job reads the
groups that something of yours is shared with, to tell people, never to show the list.

An app such as an org chart can also change them, while an administrator uses it:
`profiles::change("7").title("Head of sales").save()?`. An administrator has to allow
the app this first. It works only in a handler of a page that changes something, asked at
most 5 seconds after an administrator of the cloud clicked or pressed Enter on your page.
One click counts for one request, so change many people in one request, not in many. It is
refused for a request your page sends by itself, a job, an event, a tool for assistants or
a call of another app. It is saved at once, so call it before the first change in your own
tables or after `db::save()?`. What single sign-on delivers stays:
`profiles::changeable(&["7"])` says before what may be changed, so your page can lock the
field. The audit log names the app and the person. Who reports to whom is not in the
profile: keep that in a table of your own.

There are more: `acloud::blobs` for content and `acloud::search` to be findable. `search::find` searches your own
entries, as far as the person who asks may see them, and gives the 50 best. To go through
all of them, the last changed first, there is `search::newest`:

```rust append=contacts/src/lib.rs
use acloud::search;

#[acloud::data]
struct Search {
    words: String,
    after: Option<String>,
}

#[get("/found", read_only)]
fn found(asked: Query<Search>) -> Result<Json<search::Found>> {
    search::newest(&asked.words).after(asked.after.as_deref()).page(50).map(Json)
}
```

Give `next` back as `after` until there is none. Only `next` tells whether there is more:
a page can hold fewer hits than you asked for, even none, when the server has looked for
long enough or left out what the person may not see. In a test this happens after 100
entries, so that a test finds a list that stops too early. A `next` belongs to one search
of one person; another is refused with 422. `for hit in search::newest("spring")` turns
the pages itself. In both searches `-word` leaves out what has the word in its title or
text, and `"two words"` have to stand side by side.

An app that finds things in its own table and narrows them by words asks
`search::sift("spring", &ids)` for up to 100 entries at a time. It answers with
`matching` and `not_matching`. An id in neither is not known: the server has not taken in
its last change yet, the person may not see it, or there is no such entry. So for "all of
Pia's mails without spring" take `not_matching`, never "what is missing in `matching`".

To open something to all,
share it with `Grantee::Everyone`; `send_to_everyone()` tells everybody who may
see what a notification is about. A route that takes an `acloud::blobs::Blob` receives a file of up to 256 KiB,
the most the server takes in one request;
and `Response::blob(..)` sends one back. A page gets the files a person sends with `acloud::pages::files()`, shows
one with `.file(..)`. A module marked
`#[acloud::shell]` gives the frame a number (`#[badge]`) and lines for the home
page (`#[agenda]`).

The number is asked when a page loads, and again for one person when your plugin
sends them a notification or withdraws one. If their number changed without that,
for example because they read something, name them:
`acloud::live::changed(&Subject::person(&id))?`. Only their pages ask again.

The files a person has in Files are reached through [`acloud::files`](files.md).
To read all of a person's PDFs or photos, see [Read all files of a
kind](reading.md).

Other servers and their keys are [`acloud::fetch`](outside.md). A plugin that takes
connections itself, from devices or mail programs, has [a part that keeps
running](service.md).

Phones and other programs can ask your app under a path of its own, see
[Answer programs under a path](paths.md).

Not offered yet: making PDF or DOCX.

When the queries of a table are not enough, write SQL. Values go in with `bind`,
rows come out as tuples or as a table:

`acloud::db::statement(r#"SELECT count(*) FROM "note" WHERE "done" = $1"#).bind(false).one::<(i64,)>()?`

`ON CONFLICT` names the columns of a `#[unique]` or `#[table(unique(..))]`:
`ON CONFLICT ("name") DO NOTHING` for the unique `name` of a table.

A test needs no server. `app.stand_ins()` shows what your plugin asked for and
holds sharing and people. `app.run_jobs()`,
`app.deliver(..)`, `app.visit(..)`, `app.badge()` and `app.agenda(..)` call your
handlers. The server decides rights and limits more strictly than the test does.
The stand-ins know no rules of an administrator: on a server a rule can take
away an action that a share or ownership would give.

```sh
cd contacts
acloud-plugin migrate add_reminders
acloud-plugin package
cd ../notes
acloud-plugin add contacts
```

`acloud-plugin add` pinned in `deps/` what contacts offers and wrote one line in
`src/lib.rs`: `acloud::app!(contacts);`. With it `contacts::notify` works like
your own function. Run the command again when contacts offers something new. Put
this in `src/lib.rs` of `notes`.

```rust file=notes/src/lib.rs
acloud::app!(contacts);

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

#[acloud::events]
mod heard {
    use acloud::prelude::*;

    use super::contacts;

    #[on(contacts::NOTE_ADDED)]
    fn note_added(about: Id) -> Result<()> {
        acloud::log::info!("contacts added note {about}");
        Ok(())
    }
}
```

`notify` takes a list. Every call to another plugin takes time. One call with a
list is much cheaper than one call for each note.

Call other plugins before your first change. If you have to change something
first, call `acloud::db::save()` in between. Saved changes stay, even if the call
fails.

When one part of a request may fail on its own, such as one line of an import,
run it with `acloud::db::attempt(|| ..)`. An error undoes what that part changed
and announced, and the request goes on. It saves nothing by itself, and at most
16 attempts fit inside each other.

In a test, stand in for the other plugin. The function gets the arguments as a
tuple:

`app.stand_ins().peer("contacts::notify", |_: (Vec<i64>, String)| Ok(()));`

If your plugin also works without it, use `acloud-plugin add --optional contacts`. The
line then reads `acloud::app!(contacts, optional);`. The call answers that the plugin is not there, and you can go on. It answers
the same while the other plugin is switched off or its functions have another
shape than yours expects, so either of the two can be updated first. They find
each other by themselves once that changes.

To leave out a button that only works with the other plugin, ask
`acloud::peer::is_installed("contacts")?`. It is true while the plugin is
installed and switched on, and costs no call to it. It answers only for a plugin
you call with `--optional` or whose events you hear.

## Rights that come from other things

A wiki page may be edited by who may edit its space and is not locked out by a
restriction. Its room cannot take that from shares of its own, so its kind says
`live(guarded)`, and a guard says whose rights open it. Put this at the end of
`src/lib.rs` of `contacts`:

```rust append=contacts/src/lib.rs
#[acloud::resource("view", "edit", "share")]
struct Space;

#[acloud::resource("edit", "share", to_see = "edit")]
struct Restriction;

#[acloud::resource("share", to_see = "share", live(guarded))]
struct Draft;

#[post("/drafts/{page}/guard/{space}")]
fn guard_draft(page: Id, space: Id, locks: Json<Vec<Id>>) -> Result<()> {
    let space = Space::item(space);
    let draft = Draft::item(page);
    let mut guard = draft.live().guard().require(&[space.right("edit")]);
    for lock in locks.iter() {
        let lock = Restriction::item(*lock);
        guard = guard.require(&[lock.right("edit"), space.right("share")]);
    }
    guard.set()
}
```

Read it aloud: to enter, a person may edit the space, and for every lock may edit
with that lock or share the space. `require_to_write(..)` adds what only writing
needs; who holds what `require` asks but not that reads along.

On the page `session` names the room, see
[a text with a guard](pages.md#live-rooms).

- A guard is saved on its own, not together with your data, so the order counts.
  A change that shuts people out, such as a new lock, is
  `guard.restrict(|| save_the_lock())`: the guard first. A change that lets people
  in, such as a lock taken off, is `guard.loosen(|| remove_the_lock())`: your
  data first. Both return what the closure returns, and both leave the room
  tighter than the page, never wider, if something fails in between.
- The thing of the room is registered before its guard is said:
  `Draft::item(page).register()` when the page is made. Every thing a guard
  names is registered too, and the action is one its kind declares.
- Only a person who may share the thing of the room can say the guard, so call it
  from what a person does. A job cannot.
- Its shares open nothing in the room. Without a guard nobody is in it.
- To change a guard, say the whole guard again: `set()` replaces it, it does not
  add to it, and so do `restrict` and `loosen`. That is needed when the set of things changes, such as a page moved
  to another space or a lock added or taken off. It is not needed when somebody
  gets or loses a right on one of the things: that counts by itself, within a
  second, also for who has the room open.
- A guard goes when its thing is unregistered, and the room with its text too. It
  cannot be taken off alone.
- A named thing that is unregistered later is a right nobody holds: who had no
  other right of that list is out.
- At least one and at most 10 lists to enter, at most 10 more to write, 1 to 5
  rights in each.
- `set()` fails with denied without the right to share or in a job, with not
  found for a thing that is not registered, and with invalid for a kind without
  `live(guarded)`, an action nobody declares, a thing of another plugin or too
  many lists. Nothing changes then.
- A space everyone may edit is shared with `Grantee::Everyone`, not kept in a
  column of your own, or the guard does not know of it.
- After you changed the published page yourself, such as by restoring a version,
  call `live().clear()`: open editors start again from `value`.

## Events

Jobs, `#[on(..)]` and `#[event]` work in any plugin, also one with no other plugin next to it. The example above shows a job and a handler.

An event tells other plugins that something happened.

- **Send.** `contacts` declares it once, with a sentence others read:
  `/// A note was added.` above `#[event] pub const NOTE_ADDED: Event<Note>;`,
  or `#[event("A note was added.")]` in code without comments.
  `NOTE_ADDED.publish(&note)?` publishes it. The event carries which note, never
  its content. The sentence is English; add others with
  `#[event(de = "Eine Notiz wurde angelegt.")]`, after the English one if that is
  in the attribute too.
- **Find.** After `acloud-plugin add contacts` there is
  `contacts::NOTE_ADDED` with that sentence, so your editor offers and explains it. This also works for a plugin
  that offers no functions. The catalog lists the events of every plugin.
- **Listen.** `#[on(contacts::NOTE_ADDED)]` in a module marked `#[acloud::events]`.
  The handler takes the `Id`, the id as `String` or the whole `Delivery`. A wrong
  name does not build. Listening does not need the other plugin to be installed.

The platform has `platform::PERSON_REMOVED`, `platform::GROUP_REMOVED` and `platform::GROUP_CHANGED` in `acloud::events`; after the last one read the group again if you keep its people. There are more for things [an administrator decides about](#when-a-person-is-gone), [files](files.md) and [read texts](reading.md). In a test, `app.deliver(contacts::NOTE_ADDED, 4)` delivers an
event as if it was published.

Removing an event, or changing what it is about, needs a new major version.

### When a person is gone

`platform::PERSON_REMOVED` comes when somebody is gone for good, not while an administrator
can still bring them back. Take a `Farewell`, as `person_removed` above does, to say what
becomes of their things:

- `given_to()` is what the administrator chose: a person, a team folder or nobody.
- `things()` are the things that belonged to them, and those shared from the start that
  nobody else manages, with who else has each. What belongs to somebody else is never among
  them, also when the person could share it.
- `hand_over` works for the chosen person and for those who already hold `share`. A rule of
  the administrator can refuse it, and so can an account that is disabled: write that to the
  log and go on with the next thing, as above. Any other error goes up with `?`, the event
  comes again.
- `unregister` works for what nobody else has.
- `leave(&thing, "rosa@example.org", size)` keeps a thing that nobody else has for the
  administrators, see below.
- What you leave alone, the server settles within the hour: what nobody else has goes, the rest
  gets the chosen person as its owner or waits in a list for administrators.

The server removes shares and search entries, not your tables. An entry that names a removed
thing goes as a whole, also when it names another one: put it again for what stays.
Delete the rows of a thing after `unregister` for that thing, and other rows only by a
column that is marked `#[person(goes)]`. Rows of a thing you did not let go belong to the
others who have it.

All of it works only while this event is handled. In a test,
`app.stand_ins().remove_person("7", GivenTo::Nobody)` and then
`app.deliver(platform::PERSON_REMOVED, "7")`.

#### Leaving a thing to administrators

Some things nobody can take over at once, such as a mailbox. `leave` keeps one until an
administrator hands it over to somebody or has it deleted. They see the name of your plugin,
the name and size you give, the kind and the day, never what is inside. A name is one short
line that says which thing it is, such as an address. In the example above `person_removed`
leaves a note when its things should go to a team folder, which a note cannot. `handed_over`
and `deleted` do what the administrator decided about it.

`Ok` tells the server that it is done: it ends the row of the administrators, lets a deleted
thing go and tells the new owner, so send no notification of your own. Until then the
administrators read that it is being handed over or deleted, and the event comes again: cope
with a repeat, also when the rows are gone already. A kind your handler does not know is an
error, not `Ok`, or its rows would stay for ever. Until you answer, an administrator can take
the decision back.

Your own changes and the end of the event are two steps. If the server stops between them,
your rows are gone and the event comes again; an administrator who takes the decision back in
that gap has read that your plugin may already have carried it out. So a thing you have
deleted can wait for a decision again, empty: `handed_over` and `deleted` have to cope with a
thing that has no rows.

Write both handlers if you leave anything. They ask the administrator nothing new, but the
plugin has to hear `PERSON_REMOVED` too.

If the new owner is gone for good before you have answered, `new_owner()` is `None`, and the
thing is among the `things()` of that person when `PERSON_REMOVED` comes for them, before or
after `handed_over`. What you do not settle there goes to whom their things went, or waits
for administrators again.

At most 1,000 things of a plugin wait at a time, then `leave` is a `Limit`. Return it with
`?`: nothing of that person is cleared, also not what you had not come to yet, and the event
comes again once there is room, at most once a day.

When it comes again, settle all you still want to settle. A handler that then ends well has
answered: what it passed over and nobody else has is cleared, as always. If your plugin does
not answer for 7 days, administrators decide about what waits, without a name and a size.

What was locked before your plugin could do this, a job leaves with
`farewell::leave_later(&Mailbox::item(id), "rosa@example.org", size)`: a thing that is not
registered, or that nobody has any more and nobody was chosen to get. Called again it corrects the name and the size. No
page, person, assistant or guest of a server part can do that.

In a test `app.stand_ins().left()` lists what waits, and `app.hand_over_left("note", 1, "9")`
and `app.delete_left("note", 1)` decide and call your handler. `app.repeat_decision("note", 1)`
calls it again after it failed.

#### Afterwards

A nightly job asks `acloud::standing_of(&["7"])`: `Active`, `Away` (they can come back),
`Gone` or `Unknown`. The first two are said only of people who have something in your
plugin; what is open to everyone does not count. Delete only for `Gone`.

Say at each column with a person what becomes of the row: `#[person(goes)]` above `owner`
when it goes with them, `#[person(stays)]` above `created_by` when it stays.
`acloud-plugin check` names the columns that do not say it.

An administrator sees the kind of a thing nobody can manage, and its id if that is a number.

## Programs that speak WebDAV

File managers, phones and calendar apps read and write over WebDAV, CalDAV and
CardDAV. The crate `acloud-dav` speaks these protocols for you: see
[A DAV server of your own](dav.md).

## Change what you offer

Other plugins build against what you released. `acloud-plugin package` remembers it in
the `released` folder, and `acloud-plugin check` compares your code with it. You do not
keep version numbers by hand: when a change needs a new one, the message names
the function or field, and `acloud-plugin check --fix` writes the version for you.
`acloud-plugin check --against notes-1.0.0.acpkg` compares with a package instead.

A new function is fine with a higher version. Removing or changing a function,
a field or a choice breaks the plugins that use it, so it needs a new major
version (below 1.0: a new minor version).

To give others time to move, offer the old and the new version side by side.
Put this at the end of `src/lib.rs` of `notes`:

```rust append=notes/src/lib.rs
#[acloud::export]
pub mod api {
    use acloud::prelude::*;

    pub fn greet(name: String) -> Result<String> {
        Ok(format!("Hello {name}"))
    }
}

#[acloud::export(version = "2.0.0")]
pub mod api_next {
    use acloud::prelude::*;

    pub fn greet(name: String, language: String) -> Result<String> {
        Ok(format!("{language}: Hello {name}"))
    }
}
```

A list rarely needs every column. Write the ones you want as a struct and the
query reads only those, with the same filters, order and page. A name or type
that is not the table's does not compile.

```rust append=notes/src/lib.rs
#[derive(Fields)]
#[fields(Note)]
struct Headline {
    title: String,
}

#[get("/headlines", read_only)]
fn headlines(page: Page) -> Result<Json<Vec<String>>> {
    let query = Note::query().order_by("title").page(page);
    let found = query.only::<Headline>().all()?;
    Ok(Json(found.into_iter().map(|row| row.title).collect()))
}
```

Plugins built against 1.0 keep calling the first module, and a plugin that is
added from now on gets the newest. Remove the old module when nobody uses it.

## Limits

| What | At most |
| --- | --- |
| one call to the cloud, and its answer | 1 MiB each |
| one query | 5000 rows and 512 KiB |
| one request to your plugin | 256 KiB |
| one document of a `RichText` | 230 KiB |
| data your plugin keeps | 1 GiB |
| the page, compressed | 250 KB when built here; it is loaded once per version and kept by the browser |
| the built plugin | 8 MiB |
| the package you publish | 64 MiB, and 48 MiB unpacked without its assets and the files it reads |
| the files your plugin reads from its package | 32 MiB each, 128 MiB together with the assets, 1,500 files |

Local tests stop at the first three. `Blob::read` splits a long read by itself,
so any length works. Files a person uploads have their own limits, see
[Pages](pages.md#files).

## When the cloud learns something new

New kinds of things appear over time. A `match` on what the cloud hands you, such
as who something is shared with, needs a `_` arm for the ones you do not know.

## Finish

Your plugins are signed with a key that is yours alone. It is kept in your settings folder, never in a plugin. Show the public half with `acloud-plugin keys`, and keep a copy of the private file: without it you cannot publish new versions.

```sh
acloud-plugin test
acloud-plugin keys
acloud-plugin package
acloud-plugin publish --to ../published --url https://plugins.example.com/
```

To try the folder on your own computer, publish with `--url http://127.0.0.1:8099/`, serve it with `python3 -m http.server --bind 127.0.0.1 --directory ../published 8099`, and add it in the administration of your a.cloud under *Advanced > Registries*, with your public key. Trust it, then install the plugin from the catalog.

`acloud-plugin package` writes one signed file to `target/acloud`, which you can hand to an administrator. `acloud-plugin publish` checks the plugin and adds it to a folder. Serve that folder with any web server under the address you gave; administrators add `<address>index.json` and your public key as a registry. The address is only needed the first time.

A package built on a computer that must not hold your key is signed afterwards: `acloud-plugin sign <file>.acpkg`, run where the key is, writes the signature beside the file.

If a registry publishes for others, it needs neither their source nor a build. `acloud-plugin review <file>.acpkg --before <published>.acpkg` checks finished packages and prints what each may do and what of it is new. `acloud-plugin publish --package <file>.acpkg --before <published>.acpkg --at <address of the file> --to <folder>` signs one that is already served elsewhere, such as at a release. The folder then holds only the index and the pictures for the catalog.

Every package says which a.cloud it needs. The number comes from the SDK you build with; you never write it. An older a.cloud shows the plugin, but asks to be updated first.

### Licences

Your package contains the crates and npm packages you build on, and their licences ask that their texts come along. `package` and `publish` collect them into `THIRD-PARTY-LICENCES.txt`; administrators find it on the page of your plugin in the catalog, everybody who may open the plugin on the page "About a.cloud". Put your own `LICENSE`, and a `NOTICE` if you have one, beside `Cargo.toml`: they are packed too.

If a package has no text, the command stops and names it: see [Licences of what you pack](licences.md).

A published version never changes. For the next one raise the version in `Cargo.toml` and describe it in `listing.toml`. Migrations that were published stay as they are.
