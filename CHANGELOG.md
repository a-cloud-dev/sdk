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

### Added

- `#[acloud::service]`, a part of your plugin that keeps running, with
  `#[port(7500, secure)]` for connections and `#[step]` for everything with data.
  See the guide "A part that keeps running". `TestApp::connect(port)` tests it
  without a network.
- `acloud-plugin dev --binary` makes a certificate for the encrypted ports of your
  plugin and opens them on this computer only.
- `tell(name, text)` of that part reaches its connections on every server, once
  the transaction is kept. `TestApp::news_were_missed()` tests a lost message.
- `directory::accounts`, `directory::by_address` and `account` of `me()`: the names
  people sign in with, and whom an address belongs to.
- `[signing.<name>]` in `plugin.toml`, keys that sign tokens and are never sent.
- `bearer_signed` on a request.
