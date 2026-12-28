//! What the page needs from npm, installed beside the compiler: neither waits for
//! the other, and a missing Node is told before the code is compiled.

use std::process::{Child, Command};

use super::builder::PROGRAM;
use crate::project::Project;
use crate::{Failure, Result, messages};

#[derive(Default)]
pub struct Packages {
    installing: Option<Child>,
}

impl Drop for Packages {
    /// Lets npm end, so that no half of a package stays.
    fn drop(&mut self) {
        if let Some(npm) = &mut self.installing {
            let _ = npm.wait();
        }
    }
}

fn npm() -> Command {
    let mut npm = Command::new("npm");
    npm.args(["install", "--no-audit", "--no-fund"]);
    npm
}

fn failed() -> Failure {
    Failure::with_fix(
        "what the page needs could not be installed; npm showed why above",
        "Fix it and run: acloud-plugin build",
    )
}

impl Packages {
    pub(super) fn are_there(&self, project: &Project) -> bool {
        self.installing.is_none() && project.root.join(PROGRAM).is_file()
    }

    pub(super) fn begin(&mut self, project: &Project) -> Result<()> {
        self.begin_with(npm(), project)
    }

    fn begin_with(&mut self, mut npm: Command, project: &Project) -> Result<()> {
        if self.installing.is_none() && !self.are_there(project) {
            let started = npm.current_dir(&project.root).spawn();
            self.installing = Some(started.map_err(|_| super::node_missing())?);
        }
        Ok(())
    }

    pub(super) fn finish(&mut self, project: &Project) -> Result<()> {
        self.begin(project)?;
        let Some(mut npm) = self.installing.take() else {
            return Ok(());
        };
        let status = npm.wait().map_err(messages::unreadable_build)?;
        if status.success() {
            Ok(())
        } else {
            Err(failed())
        }
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::Packages;
    use crate::project::Project;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    const UNPACKS: &str = "mkdir -p node_modules/@a-cloud/ui/bin
        echo half > node_modules/@a-cloud/ui/bin/build.mjs
        sleep 0.5
        echo whole > node_modules/@a-cloud/ui/bin/build.mjs";

    fn plugin(name: &str) -> Result<Project, Box<dyn std::error::Error>> {
        let root = std::env::temp_dir().join(format!("acloud-npm-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&root)?;
        let manifest = "[package]\nname = \"notes\"\nversion = \"0.1.0\"\n";
        std::fs::write(root.join("Cargo.toml"), manifest)?;
        Ok(Project::open(&root)?)
    }

    fn shell(script: &str) -> Command {
        let mut shell = Command::new("sh");
        shell.args(["-c", script]);
        shell
    }

    #[test]
    fn packages_are_there_only_when_all_of_them_are() -> TestResult {
        let project = plugin("whole")?;
        let mut packages = Packages::default();

        packages.begin_with(shell(UNPACKS), &project)?;
        assert!(!packages.are_there(&project));
        packages.finish(&project)?;

        assert!(packages.are_there(&project));
        let unpacked = std::fs::read_to_string(project.root.join(super::PROGRAM))?;
        assert_eq!(unpacked, "whole\n");
        Ok(std::fs::remove_dir_all(&project.root)?)
    }

    #[test]
    fn a_missing_program_is_told_at_once_and_a_failure_at_the_end() -> TestResult {
        let project = plugin("fails")?;
        let mut packages = Packages::default();

        let missing = packages.begin_with(Command::new("no-such-program"), &project);
        packages.begin_with(shell("exit 1"), &project)?;

        assert!(missing.is_err_and(|failure| failure.to_string().contains("Node")));
        assert!(packages.finish(&project).is_err());
        Ok(std::fs::remove_dir_all(&project.root)?)
    }
}
