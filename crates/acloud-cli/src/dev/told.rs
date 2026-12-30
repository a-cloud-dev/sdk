//! What a.cloud has to say to the author while the plugin runs.

use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::Child;
use std::time::Duration;

use crate::{Result, messages as general};

const BEGUN: &str = "a begun form only reads: ";
const LOOK_AGAIN: Duration = Duration::from_millis(300);

/// Reads along until `dev` ends.
pub struct Listening(Option<Child>);

impl Drop for Listening {
    fn drop(&mut self) {
        if let Some(child) = &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn told(line: &str) -> Option<&str> {
    let (_, said) = line.split_once(BEGUN)?;
    Some(said.trim_end())
}

fn tell(line: &str) {
    if let Some(said) = told(line) {
        eprintln!("\n{said}\n");
    }
}

/// A file that still grows: its end is only the end for now.
fn read_growing(source: impl Read) {
    let mut lines = BufReader::new(source);
    let mut line = Vec::new();
    while let Ok(count) = lines.read_until(b'\n', &mut line) {
        if line.ends_with(b"\n") {
            tell(&String::from_utf8_lossy(&line));
            line.clear();
        } else if count == 0 {
            std::thread::sleep(LOOK_AGAIN);
        }
    }
}

fn read_to_end(source: impl Read) {
    for line in BufReader::new(source)
        .split(b'\n')
        .map_while(|line| line.ok())
    {
        tell(&String::from_utf8_lossy(&line));
    }
}

pub fn in_file(log: &Path) -> Result<Listening> {
    let file = std::fs::File::open(log).map_err(|e| general::file(log, e))?;
    std::thread::spawn(move || read_growing(file));
    Ok(Listening(None))
}

pub fn by(mut child: Child) -> Listening {
    if let Some(out) = child.stdout.take() {
        std::thread::spawn(move || read_to_end(out));
    }
    if let Some(errors) = child.stderr.take() {
        std::thread::spawn(move || read_to_end(errors));
    }
    Listening(Some(child))
}

#[cfg(test)]
mod tests {
    use super::told;

    #[test]
    fn only_what_is_meant_for_the_author_is_told() {
        let line = "2027-01-14T10:00:00Z  WARN request{id=1}: acloud::plugin: a begun form only reads: GET /apps/notes/sent failed\n";

        assert_eq!(told(line), Some("GET /apps/notes/sent failed"));
        assert_eq!(told("2027-01-14T10:00:00Z  WARN acloud: slow\n"), None);
    }
}
