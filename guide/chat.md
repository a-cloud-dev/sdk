# Chat and calls

A plugin can show and write the conversations of the person who is using it, and
start calls. The person allows chat and calls when the plugin is added.

Only a request of a person reaches their rooms. A job or an event handler has
none.

## A chat example

```rust
use acloud::chat::{self, Mark, Position};
use acloud::prelude::*;

#[data]
pub struct RoomLine {
    id: String,
    name: String,
    unread: u32,
}

#[data]
pub struct Said {
    id: String,
    by: String,
    text: String,
}

#[data]
pub struct Words {
    text: String,
    /// The same for every try to send these words.
    key: String,
}

#[get("/rooms", read_only)]
pub fn rooms() -> Result<Json<Vec<RoomLine>>> {
    let page = chat::rooms(None, 50)?;
    let lines = page.items.into_iter().map(|room| RoomLine {
        id: room.id,
        name: room.name,
        unread: room.unread,
    });
    Ok(Json(lines.collect()))
}

#[get("/rooms/{room}", read_only)]
pub fn messages(room: String) -> Result<Json<Vec<Said>>> {
    let timeline = chat::read(&room, None, &Position::Newest, 50)?;
    let said = timeline
        .events
        .into_iter()
        .filter(chat::Entry::is_message)
        .map(|one| Said {
            text: one.text().to_owned(),
            id: one.id,
            by: one.sender_name,
        });
    Ok(Json(said.collect()))
}

#[post("/rooms/{room}")]
pub fn say(room: String, words: Json<Words>) -> Result<()> {
    chat::say(&room, &words.0.text, &words.0.key)?;
    Ok(())
}

#[post("/rooms/{room}/read/{event}")]
pub fn read(room: String, event: String) -> Result<()> {
    chat::mark_read(&[Mark { room, event }])
}
```

## What to know

- What you write is there at once. It is not undone when the request fails later.
- Every message has a key, up to 64 bytes. Sending again with the same key sends
  once.
- Rooms that are end-to-end encrypted are listed, and writing to them fails with
  status 409.
- `chat::changes` with the token of last time says which rooms changed.
  `platform::CHAT_CHANGED` tells the plugin that there is something to ask for.
- `acloud::calls` says who is in a call. A page opens one with
  `<CallRoom room={id} title="Harbour" to="/rooms/{id}" />`: the cloud asks for
  camera and microphone and shows the call, and your page only hears who is in
  it.

## Test

The chat stand-in is under `app.stand_ins().chat`. `add_room(name, &["1", "2"])`
makes a room with the first person as its admin, `say(&room, "2", text)` writes
as someone else, `encrypt` and `start_call` set up the rest.
