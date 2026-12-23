# Calendars and contacts

`acloud::collections` reaches the calendars and address books of the person who
uses your plugin, the same ones their phone syncs. You see what they see and can
change what they can change. An event or task is iCalendar text, a contact is
vCard text.

## Read and change

```rust,no_run
use acloud::collections::{self, Batch, Kind};
use acloud::prelude::*;
use acloud::Timestamp;

/// Puts one event into the person's own calendar and gives back what takes
/// place that day.
fn plan(uid: &str, day: Timestamp) -> Result<Vec<String>> {
    let calendar = collections::all(Kind::Calendar)?
        .into_iter()
        .find(|found| found.is_default)
        .ok_or_else(Error::not_found)?;

    let event = format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//notes//EN\r\nBEGIN:VEVENT\r\n\
         UID:{uid}\r\nDTSTAMP:20270101T000000Z\r\nDTSTART:20270301T090000Z\r\n\
         DTEND:20270301T100000Z\r\nSUMMARY:Planning\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    );
    Batch::new().add(&calendar.id, uid, event).apply()?;

    let next_day = Timestamp::from_unix_seconds(day.unix_seconds() + 86_400);
    let span = collections::between(&[&calendar.id], day, next_day, None)?;
    Ok(span.occurrences.into_iter().map(|one| one.key.uid).collect())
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
- A calendar shared as `Role::Busy` shows only when something takes place:
  `masked` is true.

## Invitations and free times

`acloud::collections::scheduling` has `invitations`, `respond` and `free_busy`.

To invite somebody, write `ORGANIZER` and one `ATTENDEE` for each guest into the
event. `scheduling::addresses(&["3", "7"])` gives how people of the directory are
named there, and `scheduling::my_addresses()` starts with the address for
`ORGANIZER`. Put the name of the person into `CN`. The server brings the
invitation to the calendar of each guest and their answer back. Guests it cannot
reach are in `not_notified`. `Batch::new().quietly()` saves without inviting
anybody, for example for an imported file.

## Sharing

`collections::grant(id, &grantee, Role::Edit)` shares a whole calendar, `shares`
lists who has it, `revoke` takes it back and `leave` removes one that was shared
with the person.

## Reminders

One function hears when a reminder of an event is due. The server calls it once
for each person who may change the calendar, and `alarm.person` is that person.
A notification about `alarm.about` reaches them as long as they can read the
calendar and the plugin has the permission for calendars.

```rust,no_run
use acloud::collections::Alarm;
use acloud::notifications::Notification;
use acloud::prelude::*;

#[acloud::on_alarm]
fn remind(alarm: Alarm) -> Result<()> {
    Notification::new("reminder", &alarm.about, "/")
        .argument("title", &alarm.title)
        .send(&[alarm.person])?;
    Ok(())
}

fn main() {}
```

## Test

The test support has calendars in memory with the rights and limits of the
server. `app.ring(&key)` lets a reminder come due, and
`app.stand_ins().calendars` prepares invitations and busy times. It reads all
times as UTC and does not repeat events.

```rust,ignore
let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
let found = app.run(|| plan("a", Timestamp::from_unix_seconds(1_803_859_200)))?;
assert_eq!(found, ["a"]);
```

## Limits

| What | At most |
| --- | --- |
| one batch | 200 changes |
| one `get` | 200 objects |
| one page | 500 objects, 512 KiB |
| one object | 1 MiB, and no `data` above 900 KiB |
| one `between` | 14 months |
| collections of one person, per kind | 100 |
