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

`acloud::caller()` says which plugin calls an exported function, so a plugin can
keep something per calling plugin without trusting a name it is told.
`app.called_by("calendar")` sets it in a test.

- `live::changed_all`: many things are said changed in one call.
- `directory::accounts`, `directory::by_address` and `account` of `me()`: the names
  people sign in with, and whom an address belongs to.
- `[signing.<name>]` in `plugin.toml`, keys that sign tokens and are never sent.
- `bearer_signed` on a request.

### Fixed

`acloud-plugin migrate` counts the files in `migrations/` as well as
`schema.json`, so a migration written by hand keeps its number. `check` refuses
a number that is there twice.

An exported type named `Guest` is refused by name; it passed `cargo test` and
failed in the server build.

`#[event("A note was added.")]` takes the sentence in the attribute, so code
without comments can declare events.
