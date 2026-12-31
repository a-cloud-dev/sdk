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
*Devices* in the settings of the account. It never accepts the password of the account, and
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

`acloud-plugin dev --binary` opens the ports on `127.0.0.1` only and makes a
certificate for them, `certificate.pem` in the folder it names at the start. No
program trusts it by itself, so tell yours to accept it. Set `PLUGIN_TLS_CERT`
and `PLUGIN_TLS_KEY` to use another one. Without `--binary` your ports stay shut.

## Read and send

- `line()` takes up to 8 KiB, `line_up_to(n)` up to 1 MiB. A longer line is an
  error, and its rest is skipped.
- `bytes(n)` waits for exactly `n` bytes, up to 1 MiB at once.
- `send` takes text or bytes and waits until the other side has taken them, so a
  slow reader slows only itself.
- `.within(Duration::from_secs(30))` on any of them ends the wait with an error.

## Long work

One event may take only so long. A first walk over very many files calls
`acloud::service::breathe()` between steps: the time for the event begins again,
the share of the processor stays the same, and what arrives meanwhile waits for
the next turn.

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

## Tell connections something

A connection says what it listens to. Any request, job or step reaches it by that
name, on every server:

```rust,ignore
// in the function of the port
client.listen("milk")?;
while let Some(heard) = client.next().await? {
    match heard {
        Heard::Line(line) => { /* the other side sent something */ }
        Heard::Told(text) => { /* somebody told "milk" */ }
        Heard::Missed => { /* read the state again with a step */ }
        _ => {}
    }
}

// anywhere in your plugin, `parts` is your module marked #[acloud::service]
parts::tell("milk", "only two left")?;
```

- It leaves when the changes are saved, and not at all if they are undone.
- It is a hint and is not kept. Listen first, then read the state with a step, and
  read again after `Missed`. That arrives when a server may have lost something.
- A name has up to 200 bytes, a text up to 4 KiB, and a connection listens to up
  to 100 names. Telling the same twice in one request may arrive once.
- The administrator sees the permission for live changes in the list of your
  plugin.

In a test, tell with a request or a step and read `client.line()`.
`app.news_were_missed()` sends `Missed`.

## Work without a connection

A function marked `#[worker]` runs without anybody connecting, on every server and
as long as your plugin is on. `#[worker(8)]` runs eight of it at the same time. A
plugin with a worker needs no port. For something that happens at a fixed time and
is done quickly, a job is simpler.

This one delivers letters. The whole plugin is in `crates/acloud/tests/post`.
A step hands its answer from one part of your plugin to the other, so a row it
answers with also needs `#[derive(acloud::serde::Deserialize)]`.

```rust,ignore
    /// Takes one due letter. No other worker gets it until the claim is over.
    #[step]
    fn take_due() -> Result<Option<Letter>> {
        db::statement(
            r#"UPDATE "letter" SET "due" = $1, "tries" = "tries" + 1
               WHERE "id" = (SELECT "id" FROM "letter"
                             WHERE "state" = 'waiting' AND "due" <= $2
                             ORDER BY "due" LIMIT 1 FOR UPDATE SKIP LOCKED)
               RETURNING "id", "recipient", "text", "state", "due", "tries""#,
        )
        .bind(Timestamp::now().plus(CLAIM))
        .bind(Timestamp::now())
        .one()
    }

    #[step]
    fn finish(id: i64, state: String) -> Result<()> {
        db::statement(r#"UPDATE "letter" SET "state" = $1 WHERE "id" = $2"#)
            .bind(state)
            .bind(id)
            .execute()
            .map(|_| ())
    }

    #[step]
    fn try_later(id: i64, tries: i64) -> Result<()> {
        let pause = MINUTE * u32::try_from(tries * tries).unwrap_or(1);
        db::statement(r#"UPDATE "letter" SET "due" = $1 WHERE "id" = $2"#)
            .bind(Timestamp::now().plus(pause))
            .bind(id)
            .execute()
            .map(|_| ())
    }

    #[worker(8)]
    async fn delivery(mut news: News) -> Result<()> {
        news.listen("outbox")?;
        while news.next(MINUTE).await? {
            while let Some(letter) = take_due().await? {
                let id = letter.id.get();
                match within(LONGEST, deliver(&letter, &news)).await {
                    Ok(true) => finish(id, "sent".to_owned()).await?,
                    Ok(false) => finish(id, "failed".to_owned()).await?,
                    Err(_) if letter.tries < MOST_TRIES => try_later(id, letter.tries).await?,
                    Err(_) => finish(id, "failed".to_owned()).await?,
                }
                if news.is_ending() {
                    return Ok(());
                }
            }
        }
        Ok(())
    }
```

- `next` answers at once the first time, then when a name was told or the time is
  up. It answers `false` when the server stops or your plugin is updated. Then you
  have 10 seconds.
- A worker that returns an error begins again after 1 second, then after pauses that
  double up to 5 minutes. The administrator sees the error on the health page until
  the worker has run for a minute. One that returns `Ok` is done until the next
  start.
- All workers of a plugin together run up to 64 at once on each server.

### Once, or twice

Several workers and several servers look for work at the same time, so each takes
its piece with a claim. `FOR UPDATE SKIP LOCKED` gives a piece to one of them, and
the claim ends by itself: a piece of a server that failed comes back when its time
is up. Make the claim longer than the work may take, here 10 against 5 minutes.

A letter can go out twice. If the server fails after the other side took the letter
and before `finish`, nobody knows that it was sent. After an update the steps of the
old version are refused too. This keeps it rare:

- Ask `is_ending` right before the last message that cannot be taken back.
- Write down the result as the very next thing, with nothing in between.
- Send something the other side recognises, such as the same id at every try.

If the other side hangs up, `line()` answers `None`. That is no refusal, so try again
later.

## Connect to other servers

The running part also opens connections itself. `plugin.toml` says where to and
why, and the administrator approves each port. Until then every attempt is denied.

```toml
[connects.delivery]
ports = [25]
hosts = "any"                  # or ["mx.example.org", "*.example.org"]
why = { en = "Delivers letters", de = "Stellt Briefe zu" }

[lookups]
why = { en = "Finds the server of a recipient", de = "Findet den Server eines Empfängers" }
```

```rust,ignore
use acloud::service::dns::{self, Mx};
use acloud::service::{Trust, connect};

let servers = match dns::mx("example.org").await? {
    Some(Mx::Servers(servers)) => servers,
    Some(Mx::TakesNone) => return Ok(Outcome::Refused),
    None => return no_mx("example.org").await,
};
let mut server = connect("delivery", &servers[0].name, 25).await?;
let greeting = server.line().await?;
server.send("STARTTLS\r\n").await?;
let ready = server.line().await?;
server.encrypt(Trust::Any).await?;
```

- `connect` gives the same `Connection` a port gives. `connect_secure` encrypts
  from the first byte, `encrypt` after the other side agreed.
- `Trust::Verified` takes only a valid certificate for the name you connected to,
  `Trust::Any` takes every certificate. If the encryption fails, the connection has
  ended: connect again if you may go on without it.
- The server looks the name up and connects. Private networks, the addresses of
  the server itself and networks the administrator refuses are never reached. A
  name that leads only there answers `ErrorKind::NotFound`, like a name that does
  not exist. Write names in ASCII, `xn--...` for others.
- While an update replaces your plugin, the old version keeps its connections and
  opens no new ones. It gets `ErrorKind::Unavailable`: leave the work to the new
  version.
- On each machine a plugin has up to 100 such connections, 10 of them to one
  address, and 100 lookups at once. It may start 100 connections at once and then
  10 a second, and 500 lookups at once and then 50 a second. Beyond that the
  answer is `ErrorKind::Limit`: wait a little and try again.
  Connecting takes at most 30 seconds, and a connection on which nothing happens
  for 10 minutes ends.

### Sign in to another server

A worker that fetches mail needs the password of a mailbox. It never gets it: a
request keeps the password for one server, and a.cloud writes it into the
connection itself.

```rust,no_run
use acloud::prelude::*;
use acloud::secrets::{self, Reach};
use acloud::service::{SignIn, Trust, connect_secure};

/// In a request of the person: the password arrives once and is kept.
fn keep(id: i64, password: &str) -> Result<()> {
    let mailbox = Reach { name: "mailbox", server: "imap.example.org", port: 993 };
    secrets::set_mine(&format!("mailbox:{id}"), password, &mailbox)
}

/// In the running part.
async fn sign_in(id: i64, user: &str) -> Result<bool> {
    let mut server = connect_secure("mailbox", "imap.example.org", 993, Trust::Verified).await?;
    server.line().await?;
    server.send("a1 AUTHENTICATE PLAIN\r\n").await?;
    answer(&mut server).await?;
    server.send_secret(&format!("mailbox:{id}"), SignIn::Plain(user)).await?;
    Ok(answer(&mut server).await?.starts_with("a1 OK"))
}

/// Lines with `*` are news of the server and answer nothing.
async fn answer(server: &mut Connection) -> Result<String> {
    while let Some(line) = server.line().await? {
        if !line.starts_with('*') {
            return Ok(line);
        }
    }
    Err(ErrorKind::Unavailable.into())
}
```

- `name` is a line under `[connects]`. The key goes to exactly this name, server
  and port, and only with `Trust::Verified`.
- `SignIn::Plain` answers `AUTH PLAIN` of SMTP and `AUTHENTICATE PLAIN` of IMAP.
  `SignIn::Login` is the second answer of `LOGIN`: send the user name in Base64
  yourself, read the next question, then call `send_secret`.
- Before it, talk one step at a time: read the greeting, send one command, read the
  whole answer, then send the next. An answer of SMTP goes on while a `-` follows its
  number, one of IMAP ends with the line that begins with your word before the
  command. Only `EHLO`, `CAPABILITY`, `ID`, `NOOP` and `STARTTLS` may come before,
  every line ends with `\r\n`. Two commands at once, an unread answer or a refused
  `AUTH` end it: open a new connection.
- Send the command alone, not with the user name behind it. A key leaves once per
  connection, and after three keys that are not there no more is looked for.
- Read the answer. After a refusal, wait for the person: trying again and again
  locks them out of their mailbox.
- `ErrorKind::Conflict` from `set_mine` means the name is taken, see below.
- `set_mine` binds the key to the person who asks. It goes when their account is
  deleted or your plugin is removed. Everyone can keep 20 keys in your plugin.
  `set_for` keeps a key for the whole plugin, at most 200.
- **Every worker of your plugin can use the key of a person by its name**, whoever
  is asking. a.cloud keeps you from reading it, not from using it for the wrong
  person. Take the name from your own table, never from what someone sent.
- Of all people only the owner replaces or removes a key. For anyone else a taken name
  is `ErrorKind::Conflict`: take another one, with the id of the mailbox in it. A key
  of the plugin itself can be removed by every step.
- A job or a worker, where nobody is asking, removes the key of a person too, such as
  that of a mailbox switched off long ago. It never sets or replaces one. The audit log
  names your plugin.
- Name only servers your users trust: whoever runs the server learns the password,
  and a server that sends it back shows it to your plugin.

Each way to fail needs another sentence for the person:

| What happens | What you hear | What to say |
| --- | --- | --- |
| The password is wrong | The line of the server: `a1 NO ...` or `535 ...` | Check user name and password |
| The server cannot be reached | `connect_secure` answers `NotFound` or `Unavailable` | Check the server, or try again later |
| It hung up without a word | `line()` answers `None` | Try again later |
| No key is set for this server, or the account is disabled | `send_secret` answers `NotFound` | Type the password again |
| Your plugin may no longer keep keys | `send_secret` answers `Denied` | Ask the administrator |
| Nobody asked for a key | `send_secret` answers `Invalid` | Nothing: a mistake in your code |

In a test the server sees what was sent, `AGFubmEAc2VjcmV0` for `anna` and `secret`:

```rust,ignore
app.run(|| keep(7, "secret"))?;
let mut far = app.server("imap.example.org", 993, Certificate::Valid);
```

### Names

| Call | Answer |
| --- | --- |
| `dns::mx(domain)` | The servers for letters in the order to try them, or `Mx::TakesNone` |
| `dns::addresses(name)` | Public addresses |
| `dns::txt(name)` | Texts, each in one piece |
| `dns::ptr(address)` | The names an address claims |
| `dns::tlsa(name)` | Keys a server is known by |

`Ok(None)` is final: there is no such record. `Err` with `ErrorKind::Unavailable`
means nobody could say, so try again later. Every answer has a `ttl`, for as long
as you may keep it. `is_authentic` is always `false` for now, so do not build on a
`tlsa` record yet. `txt` of a name that belongs to the private network of the
server itself is `ErrorKind::Denied`.

A domain without an `mx` may still take letters at its own address. That is your
rule, for example:

```rust,ignore
let Some(_) = dns::addresses(domain).await? else {
    return Ok(Outcome::Refused);
};
let server = connect("delivery", domain, 25).await?;
```

In a test you play the other server:

```rust,ignore
app.stand_ins().names.mx("example.org", &[(10, "mx.example.org")]);
let mut far = app.server("mx.example.org", 25, Certificate::Valid);
client.send("deliver\n")?;
let mut visitor = far.visitor()?;
visitor.send("220 welcome\r\n")?;
assert_eq!(visitor.line()?, "STARTTLS");
```

## Several servers

An a.cloud can run on several machines. The part then runs on each, and a
connection stays on the one where it arrived. What it remembers in memory is not
shared, so keep what matters in a table.
