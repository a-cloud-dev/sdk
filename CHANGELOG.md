# Changelog

## Unreleased

### Breaking

`secrets::set` takes two arguments and is only for keys under `[signing]`. A key
for a server is kept with `set_for`, which takes the server itself or a host:

```rust,ignore
// before
secrets::set("token", value, &server.host)?;
// now
secrets::set_for("token", value, &server)?;
```

A key set for a server on a port other than 443 goes to that port only. Written
as text, such a server is `host:port`.

A webhook report your type cannot read is logged and dropped, not tried again.
Reports still waiting are dropped when you close, reopen or re-secret a webhook.

`secrets::sign_jwt` signs only with a key under `[signing]`. A request to your
own server takes `bearer_signed("token", &claims)` with either kind of key.

### Added

- `#[acloud::service]`, a part of your plugin that keeps running, with
  `#[port(7500, secure)]` for connections and `#[step]` for everything with data.
  See the guide "A part that keeps running". `TestApp::connect(port)` tests it
  without a network.
- `tell(name, text)` of that part reaches its connections on every server, once
  the transaction is kept. `TestApp::news_were_missed()` tests a lost message.
- `[signing.<name>]` in `plugin.toml`, keys that sign tokens and are never sent.
- `bearer_signed` on a request.
