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
    secrets::set("token", key, "api.example.org")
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
  200 keys.

## Test it

A test sends nothing. You say what an address answers and see what was asked.

```rust,ignore
let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
app.stand_ins().answer("https://api.example.org/", 200, r#"{"weather":"sunny"}"#);

app.run(|| connect("s3cret"))?;

assert_eq!(app.run(weather)?, "sunny");
assert_eq!(app.stand_ins().requests.len(), 1);
```
