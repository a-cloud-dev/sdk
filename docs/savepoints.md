# Savepoints: what `db::attempt` needs from the platform

Wanted in the SDK:

```rust
let outcome: Result<T> = db::attempt(|| { .. });
```

The part runs inside the transaction of the request. If it returns an error,
only its own changes are undone, and the request goes on. It cannot be built
today: after a failed statement the transaction only accepts a rollback, and the
platform offers no way to mark a point inside it.

## Contract (`wit/platform/transactions.wit`)

```wit
interface transactions {
    use types.{error};

    begin: func() -> result<_, error>;
    commit: func() -> result<_, error>;
    rollback: func() -> result<_, error>;

    savepoint: func() -> result<_, error>;
    release-savepoint: func() -> result<_, error>;
    rollback-to-savepoint: func() -> result<_, error>;
}
```

`sql.wit` itself needs no change.

## Behaviour of the host

- The three functions need an open transaction, else `invalid`.
- Savepoints form a stack. They have no names, so no text of a plugin reaches
  the database. At most 16 are open at once, else `limit`.
- `savepoint` runs `SAVEPOINT` and remembers how many effects (events, jobs,
  notifications) the transaction holds.
- `rollback-to-savepoint` runs `ROLLBACK TO SAVEPOINT` and `RELEASE`, clears
  `has_failed`, and drops the effects added since the mark. Cancelled jobs that
  were removed from the held list come back, so the list itself has to be kept,
  not only its length.
- `release-savepoint` runs `RELEASE`. If a statement failed since the mark, it
  behaves like `rollback-to-savepoint` and answers `conflict`.
- `commit` and `rollback` with open savepoints end all of them.
- Each call counts as one platform call.
- `SAVEPOINT`, `RELEASE` and `ROLLBACK TO` stay refused as statements.

## Needed first

In `crates/core/src/capabilities/sql/session.rs`, `query_open` does not put the
transaction back after a result that is too large or was cut off
(`Failure::Overflow`, `was_cut_off`). The connection is closed, so the earlier
changes are lost, but the session then holds no transaction: later statements of
the same request run on their own and are committed one by one, although the
request fails. The session should stay failed until `rollback` or `commit`.

## SDK side, once the host has it

`db::attempt` joins the transaction, calls `savepoint`, runs the closure, then
`release-savepoint` or `rollback-to-savepoint`. `db::save()` and calls to other
plugins are refused inside it. The test kit does the same with real savepoints.
