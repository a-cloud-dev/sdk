# a.cloud SDK

Interfaces, Rust SDK, command line tool and guide for writing [a.cloud](https://github.com/a-cloud-dev/a.cloud) plugins.

**Status: in development.** The first version of the crates, the `acloud-plugin` command line tool, the guide and a template are here. Plugins built with it need the new plugin engine, which is not yet part of an a.cloud release. `acloud-plugin dev` runs a plugin in a local a.cloud, and `acloud-plugin package` and `acloud-plugin publish` sign and publish it; if you cannot pull the image that `acloud-plugin dev` starts, give it a program with `--binary`. Pages of plugins can be written, built and tested, see [the guide](guide/pages.md); an a.cloud that shows them is still in development. The interfaces will change without notice until the first release.

The SDK is licensed under Apache-2.0, so a plugin can have any license. a.cloud itself is licensed under AGPL-3.0.

**For work on the SDK:** a new ability of the platform must never break a plugin that builds today, so every public enum that may grow and every struct plugins only receive is `non_exhaustive`; `crates/acloud/tests/open_types.rs` checks it.

The files in `wit/` are copies of a.cloud's. To check that they are the same text: `ACLOUD_SOURCE=<checkout of a.cloud> cargo test -p acloud --test wit_copies -- --ignored`.

`cargo test` runs everything: the crate turns on its own `testing` feature for its tests.
