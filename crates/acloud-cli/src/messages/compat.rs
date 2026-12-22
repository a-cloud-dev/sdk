use std::fmt::Display;

use semver::Version;

use crate::Failure;
use crate::compat::{At, Problem, Why};

fn set(problem: &Problem) -> String {
    match problem.at {
        At::Interface => format!("#[acloud::export(version = \"{}\")]", problem.proposed),
        At::Plugin => format!("version = \"{}\" in Cargo.toml", problem.proposed),
    }
}

fn told(problem: &Problem) -> String {
    let changes = problem.changes.join("\n  ");
    match problem.why {
        Why::Breaks => format!(
            "plugins built against {} would break with {}:\n  {changes}",
            problem.released, problem.current
        ),
        Why::Adds => format!(
            "something new needs a version above {}:\n  {changes}",
            problem.released
        ),
        Why::WentBack => format!(
            "version {} is older than the released {}",
            problem.current, problem.released
        ),
    }
}

fn todo(problem: &Problem) -> String {
    match problem.why {
        Why::Breaks => format!(
            "Undo the change, or add a new function beside the old one instead. If it has \
             to be, run: acloud-plugin check --fix (it sets {}).",
            set(problem)
        ),
        Why::Adds | Why::WentBack => {
            format!("Run: acloud-plugin check --fix (it sets {}).", set(problem))
        }
    }
}

pub fn incompatible(problems: &[Problem]) -> Failure {
    let told: Vec<String> = problems.iter().map(told).collect();
    let todo: Vec<String> = problems.iter().map(todo).collect();
    Failure::with_fix(told.join("\n"), todo.join("\n"))
}

pub fn bad_version(problem: impl Display) -> Failure {
    Failure::new(format!("a version cannot be read: {problem}"))
}

pub fn nowhere_to_write(version: &Version) -> Failure {
    Failure::new(format!(
        "no place to write version {version} was found: set it yourself"
    ))
}

pub fn nothing_released() -> Failure {
    Failure::with_fix(
        "there is nothing released to compare with",
        "Run: acloud-plugin package once, or name a package with --against.",
    )
}
