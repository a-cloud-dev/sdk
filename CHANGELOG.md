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

Calendars left the platform; the calendar is a plugin of its own.
`acloud::collections` holds address books only: `all()` and `create(&details)`
take no kind, `Batch::apply` gives back the list of what was written, and
`Kind`, `Role::Busy`, `between`, `quietly`, `masked`, `component`, `timezone`,
`collections::scheduling` and `#[acloud::on_alarm]` are gone. A subject of the
kind `calendar` is one your plugin declares itself. `collection.changed` is about
an `address-book`.

The description of a plugin names what an event is about in every language:
`text` of an event is a table, `{ en = "..." }`, also in `events.toml` and in the
index of a catalog. Code stays as it is. Build a plugin that publishes events again.

### Added

- `#[event(de = "...")]` says what happened in another language.
- `#[acloud::service]`, a part of your plugin that keeps running, with
  `#[port(7500, secure)]` for connections and `#[step]` for everything with data.
  See the guide "A part that keeps running". `TestApp::connect(port)` tests it
  without a network.
- `acloud-plugin dev --binary` makes a certificate for the encrypted ports of your
  plugin and opens them on this computer only.
- `tell(name, text)` of that part reaches its connections on every server, once
  the transaction is kept. `TestApp::news_were_missed()` tests a lost message.
- `connect` and `connect_secure` in that part open connections to other servers, and
  `service::dns` looks up `mx`, `addresses`, `txt`, `ptr` and `tlsa`. Name them under
  `[connects.<name>]` and `[lookups]` in `plugin.toml`. `TestApp::server` plays the
  other server in a test.
- `directory::accounts`, `directory::by_address` and `account` of `me()`: the names
  people sign in with, and whom an address belongs to.
- `[signing.<name>]` in `plugin.toml`, keys that sign tokens and are never sent.
- `bearer_signed` on a request.
