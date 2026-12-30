<h1 align="center">The a.cloud SDK</h1>

<p align="center">
  <strong>Write an app for a.cloud in Rust, with pages in React.</strong><br>
  A library, a command line tool, interface parts and a guide.
</p>

<p align="center">
  <a href="guide/README.md">Start with the guide</a> &nbsp; · &nbsp;
  <a href="guide/pages.md">Pages</a> &nbsp; · &nbsp;
  <a href="https://github.com/a-cloud-dev/plugins">Apps made with it</a> &nbsp; · &nbsp;
  <a href="CONTRIBUTING.md">Take part</a>
</p>

An app for [a.cloud](https://github.com/a-cloud-dev/a.cloud) is one signed file. Its server part is a WebAssembly component, its pages use the same parts as a.cloud. Sign-in, people, rights, tables, sharing, search and notifications come from the platform.

## What is here

| Folder | Holds |
| --- | --- |
| `guide` | From a new app to a published one. A test runs its examples. |
| `crates/acloud` | The library an app uses, and its test tools |
| `crates/acloud-cli` | The tool `acloud-plugin` |
| `ui` | `@a-cloud/ui`, the interface parts |
| `templates` | What `acloud-plugin new` writes |
| `wit` | Copies of the interfaces of a.cloud |

## From an idea to an app

| Command | Does |
| --- | --- |
| `acloud-plugin new` | writes a small app that works |
| `acloud-plugin dev` | runs it in an a.cloud on your computer |
| `acloud-plugin package` | makes one signed file an administrator can install |
| `acloud-plugin publish` | adds it to a [registry of your own](https://github.com/a-cloud-dev/a.cloud/blob/main/docs/plugin-registry.md) |

The [guide](guide/README.md) says what to install and goes through all four. The official App Store does not take apps of other authors yet.

## Where it stands

Before version 1.0 the interfaces may change without notice. What changed is in the [changelog](CHANGELOG.md).

## Take part

Faults and ideas go into the [issues](https://github.com/a-cloud-dev/sdk/issues), security faults into a [private report](https://github.com/a-cloud-dev/sdk/security/advisories/new). How to change the SDK is in [`CONTRIBUTING.md`](CONTRIBUTING.md), its rules in [`AGENTS.md`](AGENTS.md).

## Licence

[Apache-2.0](LICENSE), so your app can have any licence. a.cloud itself is under AGPL-3.0-or-later.
