# Open files with your app

A double click on a file in Files can open your app with it. Your app needs a
page and reads the file with [`acloud::files`](files.md). Say which files it
opens in `plugin.toml`:

```toml
[[opens]]
extensions = ["txt", "md"]
types = ["text/plain"]
path = "/open/{file}"
write = true
```

`path` is a path of your page. `{file}` is replaced by the id of the file, which
your code passes to `files::get` and `files::open`.

The person who opens the file gives your app this one file and nothing else.
Your app may change it only if you say `write = true` and the person may write
it. The person finds the file again under Files in apps and can take it back; it
is also taken back when it was not opened for 90 days.

To fill a form of your app with a file or with what another app knows, see
[Begin something in another app](beginning.md).

## New files

With `[[creates]]` the app offers to make a new file:

```toml
[[creates]]
extension = "md"
template = "blank.txt"
names = { en = "Note", de = "Notiz" }
```

The new file starts as a copy of `template`, a file in `assets/` of at most
1 MiB. Its name ends in `.docx`, `.xlsx`, `.pptx`, `.pdf`, `.txt`, `.json`,
`.bin` or `.dat`. The extension has to be one your app opens.
