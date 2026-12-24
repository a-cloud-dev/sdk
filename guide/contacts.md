# Contacts

`acloud::collections` reaches the address books of the person who uses your
plugin, the same ones their phone syncs. You see what they see and can change
what they can change. A contact is vCard text.

Calendars are not part of the platform: the calendar is a plugin with tables of
its own.

## Read and change

```rust,no_run
use acloud::collections::{self, Batch};
use acloud::prelude::*;

/// Puts one contact into the person's own address book and gives back how many
/// there are.
fn meet(uid: &str, name: &str) -> Result<usize> {
    let book = collections::all()?
        .into_iter()
        .find(|found| found.is_default)
        .ok_or_else(Error::not_found)?;

    let card = format!("BEGIN:VCARD\r\nVERSION:3.0\r\nUID:{uid}\r\nFN:{name}\r\nEND:VCARD\r\n");
    Batch::new().add(&book.id, uid, card).apply()?;

    Ok(collections::objects(&book.id, None, 500)?.items.len())
}

fn main() {}
```

- A change states which version it changes: `replace`, `remove` and `move_to`
  take the object you read. If somebody else was faster you get a conflict and
  nothing of the batch is saved. Read again and decide.
- Changes take effect at once. They are not undone if your request fails later.
- Lists come in pages: pass `next` as `after`. `get` may leave keys in `rest`.
- To stay up to date, keep the `token` of `changes` and ask with it next time.
- `entries` and `categories` give titles for long lists, such as a contact list.

## Sharing

`collections::grant(id, &grantee, Role::Edit)` shares a whole address book,
`shares` lists who has it, `revoke` takes it back and `leave` removes one that was
shared with the person.

## Test

The test support has address books in memory with the rights and limits of the
server.

```rust,ignore
let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
let count = app.run(|| meet("a", "Grace Hopper"))?;
assert_eq!(count, 1);
```

## Limits

| What | At most |
| --- | --- |
| one batch | 200 changes |
| one `get` | 200 objects |
| one page | 500 objects, 512 KiB |
| one object | 1 MiB, and no `data` above 900 KiB |
| address books of one person | 100 |
