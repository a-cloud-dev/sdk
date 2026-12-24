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

Calendars and address books left the platform; both are plugins of their own that
keep their data and answer sync programs with `[[serves]]`.
`acloud::collections`, `#[acloud::on_alarm]` and `platform::COLLECTION_CHANGED` are
gone. A subject of the kind `calendar` or `address-book` is one your plugin
declares itself.

### Added

- `people("edit")` and `people_and_actions()` of a thing: everyone who may use it, also
  in a job.
- `post = true` under `[[serves]]` names `POST` in the `Allow` header.
- `directory::accounts`, `directory::by_address` and `account` of `me()`: the names
  people sign in with, and whom an address belongs to.
- `[signing.<name>]` in `plugin.toml`, keys that sign tokens and are never sent.
- `bearer_signed` on a request.
