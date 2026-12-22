# @a-cloud/ui

The building blocks of a plugin page. This folder is the only source of them:
a.cloud draws and checks pages with the same definitions.

How to write a page is in [the guide](../guide/pages.md).

| Command | What it does |
| --- | --- |
| `pnpm install` | installs what is needed |
| `pnpm typecheck` | checks the types |
| `pnpm test` | tests the blocks, the template page and every example of the guide |
| `pnpm pack` | makes the file a.cloud depends on until the package is published |

`src/contract.ts` lists every block with its properties and events. Within one
major version it only grows. Publish with `pnpm publish`, which applies the
`publishConfig` of `package.json`.
