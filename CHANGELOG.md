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

`secrets::sign_jwt` signs only with a key under `[signing]`. A request to your
own server takes `bearer_signed("token", &claims)` with either kind of key.

### Added

- `[signing.<name>]` in `plugin.toml`, keys that sign tokens and are never sent.
- `bearer_signed` on a request.
