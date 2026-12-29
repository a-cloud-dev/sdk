//! No message may speak in the words of the server's insides.

use std::path::{Path, PathBuf};

use proc_macro2::{TokenStream, TokenTree};

const HIDDEN: [&str; 8] = [
    "store",
    "stores",
    "linker",
    "linking",
    "component",
    "components",
    "wit",
    "fuel",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn files(folder: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            files(&path, out)?;
        } else if path
            .extension()
            .is_some_and(|e| ["rs", "in", "toml", "svg"].iter().any(|k| e == *k))
        {
            out.push(path);
        }
    }
    Ok(())
}

fn is_documentation(tree: &TokenTree) -> bool {
    let TokenTree::Group(group) = tree else {
        return false;
    };
    matches!(group.stream().into_iter().next(), Some(TokenTree::Ident(i)) if i == "doc")
}

/// Every string literal that reads like a sentence, without documentation.
fn sentences(tokens: TokenStream, out: &mut Vec<String>) {
    for tree in tokens {
        if is_documentation(&tree) {
            continue;
        }
        match tree {
            TokenTree::Group(group) => sentences(group.stream(), out),
            TokenTree::Literal(literal) => {
                let text = literal.to_string();
                if text.starts_with(['"', 'r']) && text.contains(' ') {
                    out.push(text);
                }
            }
            _ => {}
        }
    }
}

/// `deps/<plugin>.wit` is a file an author sees and `surface.store` a name an author writes,
/// so both may be said.
fn hidden_words(text: &str) -> Vec<String> {
    text.replace("}.wit", "}")
        .replace("surface.store", "surface")
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .map(str::to_lowercase)
        .filter(|word| HIDDEN.contains(&word.as_str()))
        .collect()
}

/// The generated code for other plugins names the library it is made with.
fn is_generated_code(sentence: &str) -> bool {
    sentence.contains("generate!")
}

#[test]
fn no_message_uses_a_word_of_the_platform() -> Result<(), Box<dyn std::error::Error>> {
    let mut sources = Vec::new();
    for folder in [
        "acloud/src",
        "acloud-macros/src",
        "acloud-peers/src",
        "acloud-cli/src",
    ] {
        files(&root().join("crates").join(folder), &mut sources)?;
    }
    let mut found = Vec::new();
    for path in sources {
        let text = std::fs::read_to_string(&path)?;
        let tokens: TokenStream = text.parse().map_err(|e| format!("{path:?}: {e}"))?;
        let mut all = Vec::new();
        sentences(tokens, &mut all);
        for sentence in all.iter().filter(|s| !is_generated_code(s)) {
            if !hidden_words(sentence).is_empty() {
                found.push(format!("{}: {sentence}", path.display()));
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
    Ok(())
}

#[test]
fn the_guide_and_the_templates_use_plain_words() -> std::io::Result<()> {
    let mut texts = Vec::new();
    for page in std::fs::read_dir(root().join("guide"))? {
        texts.push(std::fs::read_to_string(page?.path())?);
    }
    let mut templates = Vec::new();
    files(&root().join("templates"), &mut templates)?;
    for path in templates {
        texts.push(std::fs::read_to_string(path)?);
    }

    let found: Vec<String> = texts.iter().flat_map(|text| hidden_words(text)).collect();

    assert!(found.is_empty(), "{found:?}");
    Ok(())
}
