# Mail

A plugin can read, organize and send the mail of the person who is using it. The
person allows each of these when the plugin is added.

Only a request of a person reaches their mail. A job or an event handler has no
mailbox, so keep what you need and do the work on the person's next request.

## A small mail client

```rust
use acloud::mail::{self, Draft, Marks, Purpose, Query, Selection, Sending};
use acloud::prelude::*;

#[data]
pub struct Line {
    id: String,
    from: String,
    subject: String,
    unread: bool,
}

#[data]
pub struct Read {
    message: String,
    from: String,
    subject: String,
    text: String,
}

#[data]
pub struct Answer {
    text: String,
    /// The same for every try to send this answer.
    key: String,
}

#[get("/inbox", read_only)]
pub fn inbox() -> Result<Json<Vec<Line>>> {
    let inbox = mail::mailbox(Purpose::Inbox)?;
    let page = mail::threads(&Query::in_mailbox(inbox.id), None, 50)?;
    let lines = page.items.into_iter().map(|thread| Line {
        id: thread.message,
        from: thread.sender,
        subject: thread.subject,
        unread: thread.unread > 0,
    });
    Ok(Json(lines.collect()))
}

#[get("/messages/{id}", read_only)]
pub fn open(id: String) -> Result<Json<Read>> {
    let message = one(&id)?;
    Ok(Json(Read {
        message: id,
        from: message.header.sender,
        subject: message.header.subject,
        text: message.text,
    }))
}

#[post("/messages/{id}/done")]
pub fn done(id: String) -> Result<()> {
    let message = Selection::message(id);
    mail::mark(&message, &Marks::read())?;
    mail::move_to(&message, &mail::mailbox(Purpose::Archive)?.id)
}

#[post("/messages/{id}/answer")]
pub fn answer(id: String, answer: Json<Answer>) -> Result<()> {
    let message = one(&id)?;
    let me = mail::identities()?.into_iter().find(|one| one.default);
    let me = me.ok_or_else(Error::not_found)?;
    let to = message.author.ok_or_else(Error::not_found)?;
    Draft::from(me.address)
        .to(to.address)
        .subject(format!("Re: {}", message.header.subject))
        .text(answer.0.text)
        .in_reply_to(id)
        .send_with(&Sending {
            undo_seconds: 10,
            ..Sending::key(answer.0.key)
        })?;
    Ok(())
}

fn one(id: &str) -> Result<mail::Message> {
    let mut found = mail::messages(&[id.to_owned()])?;
    found.pop().ok_or_else(Error::not_found)
}
```

## What to know

- Changes take effect at once. They are not undone when the request fails later,
  so change the mail last.
- `send` with a key sends once, however often you call it. Make the key when the
  person starts to write, not when you send.
- With `undo_seconds`, `mail::cancel` calls the message back until it leaves.
  `mail::submissions` says what became of it.
- To show a message as it was written, a page uses
  `<MailBody message={id} />`. It draws nothing a stranger could run, and asks
  the person before it loads pictures from elsewhere.
- For formatted text, give a draft the JSON of a rich text editor with
  `.document(..)`, and `.quoting(id)` to quote the message below it.
- `mail::changes` with the token of last time says which conversations changed.
  `platform::MAIL_CHANGED` tells the plugin that there is something to ask for.
- Rules, the absence reply and the signature are `mail::set_rules`,
  `mail::set_vacation` and `mail::set_signature`.

## Test

The mail stand-in is under `app.stand_ins().mail`. `receive("1", from, subject,
text)` puts a message into the inbox of the person `1`, and `send_waiting()`
sends what waits. `add_mail_attachment` adds a file to a message.
