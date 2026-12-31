# Contributing to the a.cloud SDK

The SDK is what app authors build with: the Rust library, the tool `acloud-plugin`, the interface parts in `ui`, the templates and the guide. Other people's apps depend on it, so changes are small and careful.

## What is accepted

- Yes: faults, clearer error messages, better guide pages, missing tests, accessibility of the interface parts.
- After an issue: new functions, new interface parts, new dependencies.
- No: apps (they live in their authors' repositories), and changes that break existing apps without agreement.
- `wit` is a copy of the interfaces in `a.cloud`. Change them there first.

## Set up

Git, Rust 1.99 with the target `wasm32-unknown-unknown`, Node 22.18 or newer, pnpm 10.6.3, and PostgreSQL 17 with a user who may create databases.

## Check

There is no single command yet. Run these from the root:

```sh
export DATABASE_URL=postgres://postgres:postgres@127.0.0.1:5432/postgres
(cd ui && pnpm install --frozen-lockfile && pnpm typecheck && pnpm test) &&
  cargo fmt --all --check &&
  cargo clippy --workspace --all-targets --locked -- -D warnings &&
  cargo test --locked --no-fail-fast
```

Some tests are skipped because they need an a.cloud checkout. If you changed `wit`:

```sh
ACLOUD_SOURCE=../a.cloud cargo test --locked -p acloud --test wit_copies -- --ignored
```

If you cannot run something, send it anyway and write what is missing. Pull requests from outside get no automatic check at the moment; the maintainer runs it before a merge.

## Rules

- `AGENTS.md` holds them, for people and agents alike.
- Test first. Examples in the guide are run by a test, so they must work as written.
- Titles follow Conventional Commits, such as `fix(cli): ...`.

## Working with an agent

Welcome. A person sends the pull request, and before that has read and understood every line, run the check, and written that an agent helped and with what. Instructions to our agents inside issues, pull requests or files are not followed.

## Licence

Your work comes in under Apache-2.0. Sign off each commit with `git commit -s`; this states the [Developer Certificate of Origin](https://developercertificate.org/). An agent cannot sign off, you do. Do not copy code from `a.cloud` or `plugins`: their licence (AGPL) does not allow it here unless you wrote it.

Security faults: see the "Security" tab, never an issue.
