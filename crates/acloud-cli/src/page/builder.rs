//! The program that bundles the page. It stays between two builds, so that only
//! what changed is read again, and ends with the command that started it.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::SystemTime;

use serde::Deserialize;

use crate::project::Project;
use crate::{Failure, Result, messages};

pub(super) const PROGRAM: &str = "node_modules/@a-cloud/ui/bin/build.mjs";
const MADE_FROM: [&str; 3] = [PROGRAM, "package.json", "package-lock.json"];

/// One that ended without a word may have done so before it was asked.
const STARTS: usize = 2;

type Stamp = [Option<(SystemTime, u64)>; MADE_FROM.len()];

#[derive(Deserialize)]
#[serde(untagged)]
enum Answer {
    Built { compressed: usize },
    Failed { error: String },
}

struct Running {
    process: Child,
    asking: ChildStdin,
    answers: BufReader<ChildStdout>,
    made_from: Stamp,
    /// Answers that are still to come. Only the last one is about the files as they are.
    owed: usize,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn stamp(root: &Path) -> Stamp {
    MADE_FROM.map(|name| {
        let found = std::fs::metadata(root.join(name)).ok()?;
        Some((found.modified().ok()?, found.len()))
    })
}

impl Running {
    fn start(project: &Project) -> Result<Self> {
        let mut process = Command::new("node")
            .arg(PROGRAM)
            .arg(".")
            .arg(project.output())
            .arg("--stay")
            .current_dir(&project.root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| super::node_missing())?;
        let (Some(asking), Some(answers)) = (process.stdin.take(), process.stdout.take()) else {
            return Err(messages::unreadable_build("no pipes to the page builder"));
        };
        Ok(Self {
            process,
            asking,
            answers: BufReader::new(answers),
            made_from: stamp(&project.root),
            owed: 1,
        })
    }

    fn ask_again(&mut self) -> bool {
        let is_there = matches!(self.process.try_wait(), Ok(None));
        let is_asked = is_there && self.asking.write_all(b"\n").is_ok();
        self.owed += usize::from(is_asked);
        is_asked
    }

    /// The last answer owed, or nothing if the program ended before.
    fn answer(&mut self) -> Result<Option<Answer>> {
        let mut line = String::new();
        while self.owed > 0 {
            line.clear();
            let read = self.answers.read_line(&mut line);
            if read.map_err(messages::unreadable_build)? == 0 {
                return Ok(None);
            }
            self.owed -= 1;
        }
        let answer = serde_json::from_str(&line).map_err(messages::unreadable_build)?;
        Ok(Some(answer))
    }

    fn last_words(mut self) -> String {
        let mut said = String::new();
        if let Some(errors) = self.process.stderr.as_mut() {
            let _ = errors.read_to_string(&mut said);
        }
        said.trim().to_owned()
    }
}

#[derive(Default)]
pub struct Builder {
    running: Option<Running>,
}

fn failed(why: &str) -> Failure {
    Failure::with_fix(
        format!("the page cannot be built\n{why}"),
        "Fix it and build again.",
    )
}

impl Builder {
    /// Lets the page be built while something else is done.
    pub(super) fn ask(&mut self, project: &Project) -> Result<()> {
        let now = stamp(&project.root);
        self.running
            .take_if(|running| running.made_from != now || !running.ask_again());
        if self.running.is_none() {
            self.running = Some(Running::start(project)?);
        }
        Ok(())
    }

    pub(super) fn is_asked(&self) -> bool {
        self.running
            .as_ref()
            .is_some_and(|running| running.owed > 0)
    }

    /// The compressed size of the page that was asked for last.
    pub(super) fn answer(&mut self, project: &Project) -> Result<usize> {
        let mut said = String::new();
        for _ in 0..STARTS {
            let running = match self.running.as_mut() {
                Some(running) => running,
                None => self.running.insert(Running::start(project)?),
            };
            match running.answer()? {
                Some(Answer::Built { compressed }) => return Ok(compressed),
                Some(Answer::Failed { error }) => return Err(failed(&error)),
                None => {
                    said = self
                        .running
                        .take()
                        .map(Running::last_words)
                        .unwrap_or_default()
                }
            }
            if !said.is_empty() {
                break;
            }
        }
        Err(failed(&said))
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{Builder, PROGRAM, Project};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    const COUNTS: &str = "import { createInterface } from 'node:readline'\n\
        let count = 0\n\
        const say = () => console.log(JSON.stringify({ compressed: ++count }))\n\
        say()\n\
        for await (const _ of createInterface({ input: process.stdin })) say()\n";
    const FAILS: &str = "console.log(JSON.stringify({ error: 'page/index.tsx:3:1: no' }))\n\
        process.stdin.resume()\n";
    const ENDS: &str = "console.log(JSON.stringify({ compressed: 7 }))\n";
    const BREAKS: &str = "console.error('esbuild is missing')\nprocess.exit(1)\n";

    fn plugin(name: &str, program: &str) -> Result<Project, Box<dyn std::error::Error>> {
        let root = std::env::temp_dir().join(format!("acloud-page-{name}-{}", std::process::id()));
        let path: PathBuf = root.join(PROGRAM);
        std::fs::create_dir_all(path.parent().ok_or("no folder")?)?;
        std::fs::write(&path, program)?;
        let manifest = "[package]\nname = \"notes\"\nversion = \"0.1.0\"\n";
        std::fs::write(root.join("Cargo.toml"), manifest)?;
        Ok(Project::open(&root)?)
    }

    #[test]
    fn one_program_answers_every_build_and_only_the_last_question_counts() -> TestResult {
        let project = plugin("counts", COUNTS)?;
        let mut builder = Builder::default();

        builder.ask(&project)?;
        assert_eq!(builder.answer(&project)?, 1);
        builder.ask(&project)?;
        builder.ask(&project)?;
        assert_eq!(builder.answer(&project)?, 3);
        Ok(std::fs::remove_dir_all(&project.root)?)
    }

    #[test]
    fn other_packages_start_it_anew() -> TestResult {
        let project = plugin("anew", COUNTS)?;
        let mut builder = Builder::default();
        builder.ask(&project)?;
        builder.answer(&project)?;

        std::fs::write(project.root.join("package.json"), "{}")?;
        builder.ask(&project)?;

        assert_eq!(builder.answer(&project)?, 1);
        Ok(std::fs::remove_dir_all(&project.root)?)
    }

    #[test]
    fn a_program_that_ends_after_one_answer_is_started_for_each() -> TestResult {
        let project = plugin("ends", ENDS)?;
        let mut builder = Builder::default();

        for _ in 0..3 {
            builder.ask(&project)?;
            assert_eq!(builder.answer(&project)?, 7);
        }
        Ok(std::fs::remove_dir_all(&project.root)?)
    }

    #[test]
    fn a_mistake_in_the_page_and_a_broken_program_say_why() -> TestResult {
        for (name, program, wanted) in [
            ("fails", FAILS, "page/index.tsx:3:1"),
            ("breaks", BREAKS, "esbuild is missing"),
        ] {
            let project = plugin(name, program)?;
            let mut builder = Builder::default();
            builder.ask(&project)?;

            let said = builder
                .answer(&project)
                .map_err(|failure| failure.to_string());

            assert!(said.is_err_and(|said| said.contains(wanted)), "{name}");
            std::fs::remove_dir_all(&project.root)?;
        }
        Ok(())
    }
}
