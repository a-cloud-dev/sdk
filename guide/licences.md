# Licences of what you pack

`acloud-plugin package` and `publish` collect the licence texts of every crate and npm package in your plugin by themselves. This page is for what they cannot find.

If a package has no text, the command stops and names it. Take the text from its repository, never write one yourself, put it into `licences/` and name it in `licences/list.toml`. The same list names what no lock file knows, such as fonts, word lists or an engine you built elsewhere:

```toml
[[package]]
name = "some-crate"
kind = "rust"             # or "npm"
texts = ["some-crate.txt"]
why = "The package carries none; from LICENSE of its repository"

[[data]]
name = "Words for the spelling check"
source = "https://example.com/words"
licence = "CC-BY-SA-4.0"
files = ["../surface/assets/words.dat"]
text = "words.txt"

[[data]]
name = "Fonts inside a crate"
package = "some-fonts"    # text and files are inside this crate
source = "https://example.com/fonts"
licence = "OFL-1.1"
files = ["fonts/One.ttf"]
text = "fonts/OFL.txt"

[[built]]                 # a .wasm with a Cargo.lock of its own
file = "../surface/assets/engine.wasm"
from = "../engine"
```

Paths start at the list. Every `.wasm` in `surface/assets/` has to be named under `[[built]]` or in the `files` of a `[[data]]`; `package` stops otherwise.
