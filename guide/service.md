# A part that keeps running

A device, a mail program or another service connects to a port and stays
connected. For this your plugin has one part that keeps running. It holds the
connections, and for everything with data it calls a step: an ordinary function
of your plugin.

This is a complete server for notes. A person signs in and sends one line after
the other, each is kept.

```rust,ignore
use acloud::prelude::*;

#[derive(Table)]
pub struct Note {
    pub id: Id,
    pub owner: String,
    pub text: String,
}

#[acloud::service]
mod notes {
    use acloud::prelude::*;
    use acloud::service::Connection;

    use super::{NewNote, Note};

    #[step]
    fn keep(text: String) -> Result<()> {
        let owner = me()?.id;
        Note::insert(NewNote { owner, text }).map(|_| ())
    }

    #[port(7500, secure)]
    async fn notes(mut client: Connection) -> Result<()> {
        client.send("name and password\n").await?;
        let line = client.line().await?.unwrap_or_default();
        let (name, password) = line.split_once(' ').unwrap_or_default();
        let Ok(person) = client.sign_in(name, password).await else {
            return client.send("no\n").await;
        };
        client.send("welcome\n").await?;
        while let Some(text) = client.line().await? {
            keep(text).by(&person).await?;
            client.send("kept\n").await?;
        }
        Ok(())
    }
}
```

`#[port(7500, secure)]` runs once for each connection. `line()` answers `None`
when the other side has gone or the server is about to stop. When the function ends, the connection is closed.
An error ends only this connection and is written to the log. A panic ends the
running part with all its connections, so return errors.

## Steps

- A step runs like a request: what it changed is saved when it succeeds and
  undone when it fails. A failed step does not end the connection, its error
  arrives at `await`.
- A connection itself has no database, no files and no `fetch`. Calling them
  there is an error, so write a step.
- `keep(text).by(&person)` runs the step as this person. The server asks before
  every such step whether they may still use your plugin. Without `by`, `me()` is
  your plugin, with `is_service`.
- A step takes values of its own, such as `String`, up to 1 MiB together.

## Sign in

`sign_in` accepts only a password the person made for your app under
*Security > App passwords*. It never accepts the password of the account, and
only on an encrypted connection. If the password is withdrawn, the server closes
the connection.

A device with a key of its own needs no person. Look the key up in a step and
then call `client.identified()`. A connection that neither signs in nor is
identified ends after 5 minutes, and one address may have 20 of them.

## Ports and encryption

| Written | Meaning |
| --- | --- |
| `#[port(7500, secure)]` | Encrypted from the start |
| `#[port(7500, secure_later)]` | Begins plain, `client.secure("go ahead\n").await?` switches |
| `#[port(7500, plain)]` | Never encrypted, nobody can sign in |

The server does the encryption with its own certificate. What the other side
sent before the switch is thrown away. The administrator approves each port when
your plugin is installed, and a port belongs to one plugin. Name the function in
small letters, it is the name of the port.

## Read and send

- `line()` takes up to 8 KiB, `line_up_to(n)` up to 1 MiB. A longer line is an
  error, and its rest is skipped.
- `bytes(n)` waits for exactly `n` bytes, up to 1 MiB at once.
- `send` takes text or bytes and waits until the other side has taken them, so a
  slow reader slows only itself.
- `.within(Duration::from_secs(30))` on any of them ends the wait with an error.

## Updates and restarts

Before the server stops or your plugin is updated, `line()` and `next()` answer
`None` as soon as nothing is left to read. What a connection has begun can go on
for up to 10 seconds, then it is cut. Clients connect again and reach the new
version.

## Test it

```rust,ignore
let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
app.app_password("7", "ada", "s3cret");
let mut client = app.connect(7500)?;

assert_eq!(client.line()?, "name and password");
client.send("ada s3cret\n")?;
assert_eq!(client.line()?, "welcome");
client.send("buy milk\n")?;
assert_eq!(client.line()?, "kept");
```

There is no network in a test. `app.let_pass(time)` lets the time of `within`
pass, `client.leave()` goes away.

## Several servers

An a.cloud can run on several machines. The part then runs on each, and a
connection stays on the one where it arrived. What it remembers in memory is not
shared, so keep what matters in a table.
