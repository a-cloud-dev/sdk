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
- `replace` fails with status 409 if the file changed since you read the entry,
  `create` if the name is taken.
- Write before your first database change of a request, or after `db::save()`.
  A write inside an open transaction is refused.
- Jobs and event handlers can only read, and only inside given folders.
- A request opens 64 files at most, each up to 256 MiB. A page of `children`
  holds 200.

## Test it

```rust,ignore
let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
let folder = app.stand_ins().add_folder(None, "plans");
app.stand_ins().add_file(Some(&folder), "may.txt", b"May");
app.stand_ins().give_file("1", &folder, true);

assert_eq!(app.run(|| index(&folder))?, 1);
```

`add_folder` and `add_file` make files of the person, `give_file` is their choice
in the picker, `share_file` shares with others.
