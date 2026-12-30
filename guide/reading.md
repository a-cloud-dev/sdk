# Read all files of a kind

A plugin sees the files a person [gave it](files.md). Some plugins need every
file of a kind, such as all PDFs or all photos. The administrator has to allow
it, and each person agrees for themself. What is read this way is never changed,
moved or shared.

## Declare it

```toml
[[reads_all]]
kinds = ["application/pdf"]
why = { en = "Sorts your PDFs and finds them by their text", de = "Sortiert deine PDFs und findet sie über ihren Text" }
```

`kinds` are media types, or `image/*`, `video/*` and `audio/*`, 16 at most.
Your plugin needs the capability for files, as for every use of `acloud::files`.

A kind goes by the name of the file, so the person is asked about "files named
as PDF". Do not trust the bytes: check what a file holds before you read it.

## Ask the person

```tsx
<ReadingRequest open={asking} onAnswer={({ given }) => setAsking(false)} onClose={() => setAsking(false)} />
```

a.cloud draws the question and names the kinds, your `why` and whether files
others share count. After "not now" it asks again only at a later visit, after
"no" only when the person presses a button of yours. The person takes it back
under Account, Files in apps.

## Read

```rust,no_run
use acloud::events::{Delivery, platform};
use acloud::files::{self, Part};
use acloud::prelude::*;

#[acloud::events]
mod reading {
    use super::*;

    #[on(platform::READS_CHANGED)]
    fn changed(delivery: Delivery) -> Result<()> {
        let person = delivery.subject.id;
        let kept: Option<String> = None;
        let found = files::changes(Some(&person), kept.as_deref(), 500)?;
        for entry in &found.changed {
            let content = files::open_for(&person, &entry.id)?;
            acloud::log::info!("{} has {} bytes", entry.name, content.size);
        }
        for id in &found.gone {
            acloud::log::info!("delete what you kept of {id}");
        }
        Ok(())
    }

    #[on(platform::READING_ENDED)]
    fn ended(delivery: Delivery) -> Result<()> {
        acloud::log::info!("delete all you kept of {}", delivery.subject.id);
        Ok(())
    }
}

/// A page of the person's own request leaves the person out.
fn newest() -> Result<Vec<String>> {
    let found = files::mine(None, Part { newest_first: true, limit: 50, ..Part::of("application/pdf") })?;
    Ok(found.entries.into_iter().map(|entry| entry.name).collect())
}

fn main() {}
```

| Call | Answers |
| --- | --- |
| `files::reading(person)` | whether the person agreed, to which kinds, with shared files or not |
| `files::readers()` | everybody who agreed; jobs, events and the running part only |
| `files::mine(person, part)` | pages of up to 500 files of a kind |
| `files::open_for(person, id)` | the content, outside the person's own request |
| `files::picture(person, id)` | a picture's small version, longest side 1024, as WebP |
| `files::still(person, ids)` | which of up to 500 files you may still read |
| `files::changes(person, cursor, limit)` | what is new, changed and gone since the cursor |

- Keep `cursor` with what you took from the answer, in your own table. While
  `more` is true, call again. When `anew` is true, forget what you know of this
  person first.
- `files::picture` draws what Files draws of a picture: JPEG, PNG, WebP, GIF,
  BMP and TIFF up to 64 MiB and 50 megapixels, turned upright. Any other file
  has none, and a picture that could not be drawn is not tried again for an hour.
- `reads.changed` can arrive up to a day late after some changes. Before you show
  what you kept, a text, a face, a title, ask `files::still` for those files and
  leave out the rest.
- The first walk over many files takes longer than one event may. In the
  [running part](service.md), call `acloud::service::breathe()` between steps.

## Delete what you kept

When a file is `gone`, and when `reading.ended` arrives, delete what you took
from the file: text, pictures, faces, search entries. The same when an update of
your plugin no longer declares a kind. a.cloud cannot check this and says so to
the person.

## Agents

An agent never reads by this consent, neither directly nor by a job it caused.
A person can give an agent your tools again, and then it gets at what you
stored. So in a tool call, ask `files::still` for the files behind your answer:
for an agent it names only those in the agent's folders.
The test kit does not: in `app.tool` it answers as for the person, so a local
test says nothing about what an agent's folders leave out.

a.cloud marks a job that an agent caused and keeps consent from it. It cannot
follow what you write down yourself: a tool can leave a note in your tables, and
a scheduled job, which nobody marks, reads the note later with the consent. Do
not let what a tool wrote decide which files such a job reads or what it shows
of them to the agent.

## Test it

```rust,ignore
let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
let bill = app.stand_ins().add_file(None, "bill.pdf", b"%PDF");
app.stand_ins().allow_reading("1", &["application/pdf"], false);
app.deliver_file_events()?;

app.stand_ins().remove_file(&bill);
app.deliver_file_events()?;
app.stand_ins().take_back_reading("1");
app.deliver_file_events()?;
```

The first delivery is `reads.changed`, the last `reading.ended`.
