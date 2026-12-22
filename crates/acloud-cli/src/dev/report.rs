const LINES: usize = 14;

fn blocks(output: &str) -> Vec<Vec<&str>> {
    let mut found: Vec<Vec<&str>> = Vec::new();
    let mut is_open = false;
    for line in output.lines() {
        if line.starts_with("error") {
            found.push(vec![line]);
            is_open = true;
        } else if line.trim().is_empty() {
            is_open = false;
        } else if is_open && let Some(block) = found.last_mut() {
            block.push(line);
        }
    }
    found
}

fn is_in_the_code(block: &[&str]) -> bool {
    block
        .iter()
        .any(|line| line.trim_start().starts_with("--> "))
}

pub fn condensed(output: &str) -> String {
    let in_code: Vec<Vec<&str>> = blocks(output)
        .into_iter()
        .filter(|block| is_in_the_code(block))
        .collect();
    if let Some(first) = in_code.first() {
        let mut text: Vec<String> = first.iter().take(LINES).map(|&l| l.to_owned()).collect();
        if in_code.len() > 1 {
            text.push(format!("and {} more after this one", in_code.len() - 1));
        }
        return text.join("\n");
    }
    let lines: Vec<&str> = output.lines().collect();
    let own = lines.iter().rposition(|line| line.starts_with("error"));
    let from = own.unwrap_or(lines.len().saturating_sub(LINES));
    lines[from..].join("\n")
}

#[cfg(test)]
mod tests {
    use super::condensed;

    #[test]
    fn the_first_mistake_in_the_code_is_shown_alone() {
        let output = "   Compiling notes v0.1.0\n\
            error[E0308]: mismatched types\n --> src/lib.rs:3:5\n  |\n\n\
            error: expected `;`\n --> src/lib.rs:9:1\n\n\
            error: could not compile `notes`\n\
            error: the plugin does not compile; the compiler showed the lines above\n";
        let shown = condensed(output);
        assert!(shown.starts_with("error[E0308]"), "{shown}");
        assert!(shown.contains("src/lib.rs:3:5"), "{shown}");
        assert!(shown.ends_with("and 1 more after this one"), "{shown}");
        assert!(!shown.contains("Compiling"), "{shown}");
    }

    #[test]
    fn a_message_of_the_command_is_shown_with_its_advice() {
        let output = "   Compiling notes\nerror: listing.toml is missing\nCopy one.\n";
        assert_eq!(
            condensed(output),
            "error: listing.toml is missing\nCopy one."
        );
    }
}
