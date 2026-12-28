# Your page in the catalog

People find your plugin in the catalog. `listing.toml` says what they see there.
`acloud-plugin new` already wrote a working one, with an icon in `assets`.
Every plugin has the same fields.

```toml
category = "productivity"
icon = "assets/icon.svg"
video = "assets/demo.mp4"

[names]
en = "Notes"
de = "Notizen"

[summaries]
en = "Keep short notes."
de = "Kurze Notizen festhalten."

[descriptions]
en = "Write down what you must not forget."
de = "Schreibe auf, was du nicht vergessen darfst."

[[screenshots]]
file = "assets/list.png"

[screenshots.alt]
en = "A list of three notes"
de = "Eine Liste mit drei Notizen"

[[changelog]]
version = "0.1.0"
date = "2026-01-31"

[changelog.entries]
en = ["First version."]
de = ["Erste Version."]
```

`video` and `screenshots` may be left out. All other fields are needed.
`en` is needed. Every language under `[names]` needs all other texts too.
The name is also what the bar of a.cloud shows while your plugin is open, in English
or German; people with another language see the English one.
The version in `Cargo.toml` needs an entry in the changelog.

| What | Kind | Size | Width and height |
| --- | --- | --- | --- |
| Icon | `.svg` | up to 64 KiB | square `viewBox` |
| Icon | `.png`, `.webp` | up to 256 KiB | square, 128 to 1024 |
| Screenshot, at most 8 | `.png`, `.webp` | up to 1 MiB | 640x360 to 3840x2400 |
| Video | `.mp4` | up to 8 MiB | any |

A name has up to 40 characters, a summary 120, a description 4000.
Files live in the `assets` folder of your plugin. Addresses on the web are not
accepted. An `.svg` must not run scripts or load other files.

`acloud-plugin test`, `acloud-plugin check`, `acloud-plugin package` and `acloud-plugin publish` check all
of this. The message names the file and says what to do.
