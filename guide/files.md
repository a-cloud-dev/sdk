# Files

`acloud::files` reaches the files and folders a person gave your plugin, with
that person's rights. You see nothing else. A folder that was given holds for
everything inside it.

## Ask for a file

The page shows the file picker and passes on what was chosen. The person sees
what your plugin gets, and decides whether it may change it.

```tsx
<FilePicker label="Add a folder" kind="folder" write open={picking} onClose={() => setPicking(false)} onChoose={({ id }) => visit.post('/folders', { id })} />
```

The person can take it back at any time under Account, Files in apps. From then
on the file is not found.

## Read all files of a kind

A plugin that needs every PDF or photo of a person asks for that: see
[reading.md](reading.md).

## Read and write

```rust,no_run
use acloud::prelude::*;
use acloud::{blobs, files};

/// Writes the names of a folder into `index.txt` inside it.
fn index(folder: &str) -> Result<usize> {
    let entries = files::all(Some(folder))?;
    let names: Vec<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
    let mut upload = blobs::create("index.txt", "text/plain")?;
    upload.write(names.join("\n").as_bytes())?;
    let text = upload.finish()?;

    match entries.iter().find(|entry| entry.name == "index.txt") {
        Some(found) => found.replace(&text)?,
        None => files::create(folder, "index.txt", &text)?,
    };
    Ok(entries.len())
}

fn main() {}
```

- `files::all(None)` is everything that was given, `files::granted()` the folders
  with who gave each. `get`, `children` and `open` do one thing each.
- `open` gives a `Blob`. Read a large one in pieces with `reader()`, see
  [Pages](pages.md#files).
- `replace` keeps the new content as a version that nothing overwrites later.
  An editor that saves while a person types uses `autosave` instead: it keeps one
  running version until 15 minutes pass without a save.
- `replace_end(kept, &end)` and `autosave_end(kept, &end)` save a file of which only
  the end changed: the first `kept` bytes stay, `end` follows them. Good for large
  files with small changes, as a PDF that grows with every save.
- `set_preview(&picture)` gives a file the picture Files shows of it: a PNG or
  JPEG of 1 MiB and 4096 x 4096 points at most, until the file changes. Images,
  PDF and text keep the picture the cloud draws. In a test,
  `app.stand_ins().preview(id)` is what would be shown.
- `replace` and `autosave` fail with status 409 if the file changed since you
  read the entry, `create` if the name is taken.
- Write before your first database change of a request, or after `db::save()`.
  A write inside an open transaction is refused.
- Jobs and event handlers can only read, and only inside given folders.
- A request opens 64 files at most, each up to 256 MiB. A page of `children`
  holds 200.

## Hear about changes

```rust,no_run
use acloud::events::platform;
use acloud::files::Node;
use acloud::prelude::*;

#[acloud::events]
mod watching {
    use super::*;

    #[on(platform::FILE_CHANGED)]
    fn changed(node: Node) -> Result<()> {
        match node {
            Node::File(id) => acloud::log::info!("read {id} again"),
            Node::Folder(id) => acloud::log::info!("list {id} again"),
        }
        Ok(())
    }

    #[on(platform::FILE_REMOVED)]
    fn removed(node: Node) -> Result<()> {
        acloud::log::info!("forget {}", node.id());
        Ok(())
    }

    #[on(platform::FOLDER_WITHDRAWN)]
    fn withdrawn(node: Node) -> Result<()> {
        acloud::log::info!("forget all of {}", node.id());
        Ok(())
    }
}

fn main() {}
```

- You hear only about what was given. More than 500 changes inside one folder
  arrive as one change of the folder.
- You hear your own writes too. Do not answer a change with another one.
- An event can arrive twice and a little later, up to a minute for a lost right.
  A handler cannot write files.

## Tell somebody about a file

A notification can be about a file. Only the people you name hear of it, and only
if they may open the file, so its name reaches nobody else:

```rust,ignore
let plan = files::get(&id)?;
Notification::new("mentioned", &plan, format!("/edit/{id}"))
    .argument("name", &plan.name)
    .send(&[person])?;
```

The answer says how many of them that were. Not to be combined with
`send_to_everyone`.

## Test it

```rust,ignore
let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
let folder = app.stand_ins().add_folder(None, "plans");
app.stand_ins().add_file(Some(&folder), "may.txt", b"May");
app.stand_ins().give_file("1", &folder, true);

assert_eq!(app.run(|| index(&folder))?, 1);
```

`add_folder` and `add_file` make files of the person, `give_file` is their choice
in the picker, `share_file` shares with others. `write_file`, `remove_file` and
`take_back_file` are what they do later, `pass_time` and `file_versions` show
what Files keeps, and `app.deliver_file_events()` hands
your handlers what the server would have told them.

## Files your plugin brings

Words, tables or a model can come in the package. Name their folder at the top of
`plugin.toml`:

```toml
package_files = "data"
```

```rust
use acloud::package;
use acloud::prelude::*;

#[get("/words/{language}", read_only)]
fn words(language: String) -> Result<Json<Vec<String>>> {
    let words = package::file(&format!("words/{language}.txt"))?;
    let text = String::from_utf8_lossy(&words.bytes()?).into_owned();
    Ok(Json(text.lines().map(str::to_owned).collect()))
}

/// One row of a table whose rows are all 64 bytes long.
#[get("/row/{number}", read_only)]
fn row(number: u32) -> Result<Json<Vec<u8>>> {
    let start = u64::from(number) * 64;
    Ok(Json(package::read("tables/rows.dat", start, 64)?))
}

fn main() {}
```

- Paths start inside the folder. A path that is not in it answers 404, whatever it
  looks like, so a name from outside needs no check of its own. `package::files()`
  lists all.
- No administrator has to approve it: nobody but your plugin reads these files, and
  they never change while a version runs.
- `read` takes the part you need, and `reader()` goes through a large file without
  having it in memory. Every started 1,000,000 bytes are one call to the cloud.
- Take the `file` once if you read several parts. After an update of your plugin it
  answers 409 instead of mixing two versions. `edition()` stays the same as long as
  the content does: a good key for what you made from a file.
- Names have letters, digits, `.`, `_` and `-`. Name a `.wasm` or `.js` among them in
  the [list of licences](licences.md).
- Tests read the folder itself.
- It needs a.cloud 0.8.4.
