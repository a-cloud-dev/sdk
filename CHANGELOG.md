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

Chat and calls left the platform: `acloud::chat`, `acloud::calls`, the element
`CallRoom`, `platform::CHAT_CHANGED` and `stand_ins().chat` are gone.

Mail is only sent. `acloud::mail` keeps `identities`, `Draft`, `Sending`,
`cancel` and `submissions`. Everything that reads or sorts mail is gone, with
rules, the absence reply, the signature, saved drafts, `quoting`, `in_reply_to`,
`forward`, `Sending::replaces`, the element `MailBody` and `platform::MAIL_CHANGED`.
In a test, `stand_ins().mail.sent()` has the drafts that left.

### Added

- `files::set_preview`: the picture Files shows of a file.

- `directory::accounts`, `directory::by_address` and `account` of `me()`: the names
  people sign in with, and whom an address belongs to.
- `[signing.<name>]` in `plugin.toml`, keys that sign tokens and are never sent.
- `bearer_signed` on a request.
