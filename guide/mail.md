# Mail

A plugin can send mail for the person who is using it, through the mail server
the administrator has set up. The administrator allows this when the plugin is added.

This way only sends: a plugin cannot read mail with it, and an answer goes to the
address of the person, not to your plugin.

Only a request of a person sends. A job or an event handler has nobody to send
for. To send later, hand the message over now with `send_at`.

## An invitation

```rust
use acloud::mail::{self, Draft, Sending};
use acloud::prelude::*;

#[data]
pub struct Invitation {
    to: String,
    text: String,
    /// The same for every try to send this invitation.
    key: String,
}

#[post("/invitations")]
pub fn invite(invitation: Json<Invitation>) -> Result<Json<String>> {
    let Json(invitation) = invitation;
    let me = mail::identities()?.into_iter().find(|one| one.default);
    let me = me.ok_or_else(Error::not_found)?;
    let sent = Draft::from(me.address)
        .to(invitation.to)
        .subject("Come to the harbour")
        .text(invitation.text)
        .send_with(&Sending {
            undo_seconds: 10,
            ..Sending::key(invitation.key)
        })?;
    Ok(Json(sent.id))
}

#[post("/invitations/{id}/undo")]
pub fn undo(id: String) -> Result<()> {
    mail::cancel(&id)
}
```

## What to know

- `mail::identities` is empty while no mail server is set up or the person has no
  confirmed address. Say so on your page instead of offering to send.
- A message leaves with the name of the person and the address of the server.
  Answers go to the confirmed address of the person.
- Sending takes effect at once. It is not undone when the request fails later, so
  send last.
- `send` with a key sends once, however often you call it. Make the key when the
  person starts to write, not when you send.
- With `undo_seconds`, up to 120, `mail::cancel` calls the message back until it
  leaves. `mail::submissions` says what became of it, for each recipient.
- For formatted text, give a draft the JSON of a rich text editor with
  `.document(..)`. The cloud makes the text without formatting from it.
- `.attach(&blob)` adds a file, for example an invitation for a calendar with
  its own media type.

## Limits

| What | At most |
| --- | --- |
| recipients of one message | 100 |
| attachments of one message | 20, together 20 MiB |
| messages of one person | 100 an hour, to 500 recipients |
| `send_at` | a year ahead |

## Test

The mail stand-in is under `app.stand_ins().mail`. `send_waiting()` sends what
waits, and `sent()` has the drafts that left. The address of a person is
`<id>@example.org`, or the one you set with `confirm_address`. With `is_off` set to
`true`, no mail server is set up.
