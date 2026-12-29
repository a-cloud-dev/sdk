# Other servers and their keys

`acloud::fetch` asks other servers and `acloud::secrets` keeps the keys for
them. Name the servers in `plugin.toml`. The administrator approves them before
your plugin reaches any.

```toml
[fetch]
hosts = ["api.example.org"]

[secrets]
token = "The key of your account"
```

## Ask

```rust,no_run
use acloud::prelude::*;
use acloud::{fetch, secrets};

#[derive(acloud::serde::Deserialize)]
#[serde(crate = "acloud::serde")]
struct Today {
    weather: String,
}

/// Keeps the key a person typed. It can be used, never read back.
fn connect(key: &str) -> Result<()> {
    secrets::set_for("token", key, "api.example.org")
}

fn weather() -> Result<String> {
    let today: Today = fetch::get("https://api.example.org/today")
        .bearer("token")
        .send()?
        .json()?;
    Ok(today.weather)
}

fn main() {}
```

- The server puts the key in. Your plugin never sees it, and it only goes to the
  server it was set for.
- `bearer` writes `Authorization: Bearer`, `secret_header` puts the key into any
  other header. After a redirect to another server, keys are left out.
- A status such as 404 is an answer, not an error: look at `status`. `json`
  fails for one that is not a success.
- Only `https`. A request waits 10 seconds, at most 30 with `timeout`.
- Ask before your first database change of a request, or after `db::save()`.
- One request of a page sends 32 at most, your plugin 600 a minute. You send up
  to 32 MiB and receive up to 64 MiB. A large answer arrives as a `Blob`, read
  it in pieces with `reader()`.
- A key is one line of at most 4096 bytes, its name a-z 0-9 `_ - . :`, at most
  200 keys, and 20 more for each person with `secrets::set_mine`.

## Test it

A test sends nothing. You say what an address answers and see what was asked.

```rust,ignore
let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
app.stand_ins().answer("https://api.example.org/", 200, r#"{"weather":"sunny"}"#);

app.run(|| connect("s3cret"))?;

assert_eq!(app.run(weather)?, "sunny");
assert_eq!(app.stand_ins().requests.len(), 1);
```

## Settings of the administrator

A field of `#[derive(Settings)]` is entered on the page of your plugin in the
administration. Say there what it is, in `plugin.toml`:

```toml
[settings.harbour]
name = { en = "Harbour", de = "Hafen" }
hint = { en = "Tides are shown for this place.", de = "Die Gezeiten gelten für diesen Ort." }
example = { en = "Hamburg" }
required = true

[settings.first_day]
name = { en = "First day of the week", de = "Erster Tag der Woche" }
choices = [
    { value = "monday", name = { en = "Monday", de = "Montag" } },
    { value = "sunday", name = { en = "Sunday", de = "Sonntag" } },
]
```

- A `String` is a text or, with `choices`, a choice. An `i64` is a whole number,
  a `bool` a switch.
- As long as a required setting is empty, the administrator is told what your
  plugin still needs. A field without a default that is no `Option` is always
  required.
- Passwords and keys are no settings: name them under `[secrets]`.

## A server of your own

A server that runs beside a.cloud has no address you could write down. Say what
you need it for, the administrator enters where it is.

```toml
[servers.requests]
why = { en = "Sends your web requests" }
# many = true, if several may be entered
```

```rust,ignore
use acloud::{fetch, secrets, servers};

let Some(server) = servers::list("requests")?.into_iter().next() else {
    return Ok("Ask your administrator to enter the server".to_owned());
};
secrets::set_for("token", key, &server)?;
fetch::get(&server.url("/status")).bearer("token").send()?;
```

- Keys can be set for an entered server as for a named one, and are removed with
  it.
- A server in the administrator's own network is reached only when they say so.
- A test enters it with `app.stand_ins().server("requests", "files.example.org",
  8443)`.

## Passes signed with a key

Some servers accept a short token (a JWT, HS256) instead of the key itself. A
call server takes one as the ticket of a person's browser and as the
authorization of its own API, both signed with one key. Name such a key under
`[signing]` and say what it is for. The administrator types it on your plugin's
settings page, is asked again when an update adds one, and nobody sees it again.

```toml
[signing.ticket_key]
why = { en = "Signs the tickets of calls" }
```

```rust,ignore
let claims = json!({
    "exp": Timestamp::now().unix_seconds() + 60,
    "video": { "room": room, "roomJoin": true },
});

// Into your own request: the cloud signs, you never hold the token. Only to a
// server the administrator entered.
fetch::post(server.url("/twirp/livekit.RoomService/ListParticipants"))
    .bearer_signed("ticket_key", &claims)
    .json(&json!({ "room": room }))?
    .send()?;

// To hand to a browser: you get the token itself.
let ticket = secrets::sign_jwt("ticket_key", &claims)?;
```

- `exp` is required and at most six hours ahead. The key has at least 32 bytes.
- `secrets::set("ticket_key", value)` keeps such a key from your own page. A
  `[signing]` key is never sent as it is.
- `bearer_signed` also takes a `[secrets]` key, then only to the server that key
  is set for. `sign_jwt` does not: whoever holds a token can use it anywhere the
  key counts.
- Tokens of a test are not signed, so they can be read.

## Sign with a key nobody sees

Mail is signed so that the receiver can tell it comes from your domain (DKIM).
a.cloud makes such a key and keeps it. Neither your plugin nor the
administrator ever sees its private half.

```toml
[signing.mail-a]
kind = "rsa-sha256"
why = { en = "Signs the mail you send" }

[signing.mail-b]
kind = "rsa-sha256"
why = { en = "Signs the mail you send" }
```

Do this in order:

1. Ask for the public half, which makes the key:
   `let public = secrets::public_key("mail-a")?;`
2. Have it published: for DKIM, a TXT entry at `mail-a._domainkey.<domain>` with
   `v=DKIM1; k=rsa; p=<public>`. Every domain publishes the same `p`.
3. Check that DNS shows it, and give it time to reach everyone.
4. Sign: `let signature = secrets::sign("mail-a", header.as_bytes())?;`
5. To change the key, do 1 to 3 with `mail-b` and sign with it. Keep the old
   entry in DNS until mail signed with it has been checked, a few days, then
   remove it there and call `secrets::remove("mail-a")`. The name then gets a
   new key at the next change.

- `sign` never makes a key. Before step 1, and after a key is removed, it fails
  with `ErrorKind::NotFound`: hold the mail back or send it unsigned, as your
  app decides.
- RSA with 2048 bits and SHA-256, at most 64 KiB at once. For DKIM that is the
  header to sign, not the message.
- A server signs 600 times a minute for one plugin; more fails with
  `ErrorKind::Limit`.
- Removing the key in use means a new one, and a new entry in DNS, before mail
  is signed again.
- The key stays through updates and going back to an older version. It is
  deleted when the plugin's data is deleted. A backup holds it encrypted with
  the key of your cloud; restoring an older backup can bring back an older key,
  so compare `public_key` with DNS afterwards.
- Signatures of a test are not real: they hold the public half and the bytes.

## Let a service report to you

A forge, a payment service or a build server calls an address of yours. Name
each kind in `plugin.toml` and say how the sender signs.

```toml
[webhooks.git]
title = { en = "Hear about pushes" }
signature = { scheme = "hmac-sha256", header = "X-Hub-Signature-256", prefix = "sha256=" }
```

```rust,ignore
let hook = webhooks::open("git", &project.id)?;
// Show hook.url and hook.secret now, neither can be read again.

#[acloud::webhooks]
mod outside {
    use super::*;

    #[webhook]
    fn git(about: Id, push: Push) -> Result<()> { .. }
}
```

- Schemes: `hmac-sha256` over the body, `timestamped-hmac-sha256`
  (`t=..,v1=..`), `jwt-hs256` with the body's SHA-256 in the claim `sha256` (or
  `claim`), and `token`, the secret itself in a header.
- `set_secret` is for a service that hands out the secret, `close` ends the
  address.
- The server answers the sender at once. Your function runs afterwards, like a
  job: no person is signed in, it may run again after a failure.
- A report seen before is dropped for signed schemes. If two real reports can
  be equal, write `repeats = "deliver"`.
- In a test, `app.report("git", &project.id, br#"{...}"#)` runs it.

A link you give away yourself needs the public address of the cloud:
`acloud::cloud_address()?` gives `https://cloud.example.com`, without a slash at the
end. The administrator can change it later, so a name other servers must recognise
for ever belongs into a table of your own. In a test, `app.set_cloud_address(...)` sets it.

## Answer programs

A calendar or a phone can sync with your plugin. It answers paths of the server
itself; the administrator approves each one, and programs sign in with an app
password.

```toml
[[serves]]
path = "/remote.php/dav/plans"
name = { en = "Sync of plans" }
post = true

[dav]
compliance = ["calendar-access"]

[[dav.principal]]
namespace = "urn:ietf:params:xml:ns:caldav"
name = "calendar-home-set"
href = ["/remote.php/dav/plans/{user}/"]
```

- One function marked `#[acloud::serve]` gets every request below the paths, with
  any method. `post = true` tells programs in the `Allow` header of a path under
  `/remote.php/dav/` that it answers `POST`.
- `redirect = "/remote.php/dav/"` forwards a path such as `/.well-known/caldav`
  instead of answering it.
- `[[dav.principal]]` says where programs find the things of a person. `{user}` is
  their name in a path, `mailto:{email}` their confirmed address and
  `principal:principals/users/{account}` their own account.
