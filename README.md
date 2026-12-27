# a.cloud SDK

Interfaces, Rust SDK, command line tool and guide for writing [a.cloud](https://github.com/a-cloud-dev/a.cloud) plugins.

**Status: in development.** The crates, the `acloud-plugin` command line tool, the guide and templates are here. a.cloud 0.7.1 runs plugins and shows their pages. `acloud-plugin dev` runs yours in a local a.cloud, `acloud-plugin package` and `acloud-plugin publish` sign and publish it. Start with [the guide](guide/README.md) and, for pages, [pages](guide/pages.md). The interfaces may change without notice before 1.0.

The SDK is licensed under Apache-2.0, so a plugin can have any license. a.cloud itself is licensed under AGPL-3.0.

**For work on the SDK:** a new ability of the platform must never break a plugin that builds today, so every public enum that may grow and every struct plugins only receive is `non_exhaustive`; `crates/acloud/tests/open_types.rs` checks it.

The files in `wit/` are copies of a.cloud's. To check that they are the same text: `ACLOUD_SOURCE=<checkout of a.cloud> cargo test -p acloud --test wit_copies -- --ignored`.

`cargo test` runs everything: the crate turns on its own `testing` feature for its tests.
