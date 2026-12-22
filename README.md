# a.cloud SDK

Interfaces, Rust SDK, command line tool and guide for writing [a.cloud](https://github.com/a-cloud-dev/a.cloud) plugins.

**Status: in development.** The first version of the crates, the `acloud` command line tool, the guide and a template are here. Plugins built with it need the new plugin engine, which is not yet part of an a.cloud release. `acloud dev` runs a plugin in a local a.cloud, and `acloud package` and `acloud publish` sign and publish it; the a.cloud image that `acloud dev` starts is not published yet. Pages of plugins can be written, built and tested, see [the guide](guide/pages.md); an a.cloud that shows them is still in development. The interfaces will change without notice until the first release.

The SDK is licensed under Apache-2.0, so a plugin can have any license. a.cloud itself is licensed under AGPL-3.0.
