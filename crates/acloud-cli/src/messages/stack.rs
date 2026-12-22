use std::fmt::Display;
use std::path::Path;

use crate::Failure;

const OTHERWISE: &str =
    "Or use an a.cloud you run yourself: acloud dev --server http://127.0.0.1:<port>";

pub fn docker_missing() -> Failure {
    Failure::with_fix(
        "Docker is not installed; acloud uses it to run a.cloud and PostgreSQL",
        format!("Install it from https://docs.docker.com/get-docker/ and try again. {OTHERWISE}"),
    )
}

pub fn docker_stopped() -> Failure {
    Failure::with_fix(
        "Docker is not running",
        format!("Start Docker and try again. {OTHERWISE}"),
    )
}

pub fn docker_failed(reason: &str) -> Failure {
    Failure::new(format!("Docker did not do it: {reason}"))
}

pub fn not_ours(kind: &str, name: &str) -> Failure {
    Failure::with_fix(
        format!("a {kind} called {name} exists that acloud did not create; it is left alone"),
        "Rename or remove it yourself, then try again.",
    )
}

pub fn image_unavailable(image: &str) -> Failure {
    Failure::with_fix(
        format!("{image} cannot be loaded; it may not be published yet"),
        "Use an a.cloud you have: --server <address> or --binary <program>",
    )
}

pub fn image_version(image: &str, found: &str, wanted: &str) -> Failure {
    Failure::with_fix(
        format!("{image} is a.cloud {found}, this acloud was made for {wanted}"),
        "Update acloud, or remove the image so it is loaded again.",
    )
}

pub fn never_ready(what: &str) -> Failure {
    Failure::with_fix(
        format!("{what} did not become ready"),
        "Try again. To start empty: acloud dev --fresh",
    )
}

pub fn interrupted() -> Failure {
    Failure::new("stopped")
}

pub fn server_stopped(log: &str) -> Failure {
    Failure::with_fix(
        format!("a.cloud stopped while starting:\n{log}"),
        "To start empty: acloud dev --fresh",
    )
}

pub fn server_program_stopped(log: &Path) -> Failure {
    Failure::with_fix(
        "a.cloud stopped while starting",
        format!("Its messages are in {}", log.display()),
    )
}

pub fn port_taken(port: u16) -> Failure {
    Failure::with_fix(
        format!("something else already listens on 127.0.0.1:{port}"),
        "Stop it, or stop the other acloud dev of this plugin.",
    )
}

pub fn no_port(problem: impl Display) -> Failure {
    Failure::new(format!("no free port on this computer: {problem}"))
}

pub fn outside_database() -> Failure {
    Failure::with_fix(
        "--fresh does not empty the database named by DATABASE_URL",
        "Unset DATABASE_URL, or give an empty database.",
    )
}
