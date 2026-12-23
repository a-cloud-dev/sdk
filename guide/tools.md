# Tools for assistants

A person can let an assistant work for them. A tool is a function it may call.

```rust
use acloud::prelude::*;
use acloud::tools::Outcome;

#[derive(Table)]
pub struct Note {
    pub id: Id,
    pub title: String,
}

#[acloud::tools]
pub mod assistant {
    use acloud::prelude::*;
    use acloud::tools::Outcome;

    use super::{NewNote, Note};

    #[tool(read, about = "Find notes by a word in their title.")]
    fn find_notes(word: String, most: Option<u32>) -> Result<Outcome> {
        let titles: Vec<String> = Note::query()
            .all()?
            .into_iter()
            .filter(|note| note.title.contains(&word))
            .map(|note| note.title)
            .take(most.map_or(10, |most| most as usize))
            .collect();
        Outcome::new(format!("{} notes", titles.len())).data(&titles)
    }

    #[tool(write, about(en = "Write a note.", de = "Schreibt eine Notiz."))]
    fn add_note(title: String) -> Result<String> {
        Note::insert(NewNote { title })?;
        Ok("Written.".to_owned())
    }
}

fn main() {}
```

The name of the function is the name of the tool, and its arguments are what the
assistant has to give. They can be text, numbers, `bool`, `Uuid`, a `Vec` of
these, and `Option` for what may be left out. `about` is what the assistant and
the person read, so say what the tool does, in English and in other languages if
you like.

A tool runs as the person the assistant works for: it can do what they can and
nothing more. A tool marked `read` cannot change anything. Answer with words for
the assistant to read, and with `data` when a program could use it too. An error
such as `Error::invalid("there is no such list")` is told to the assistant.

`acloud-plugin build` lists the tools in the manifest. A test calls them the way
an assistant does:

```rust,ignore
let found = app.tool("find_notes", &json!({ "word": "milk" }))?;
assert_eq!(found.text, "1 notes");
```
