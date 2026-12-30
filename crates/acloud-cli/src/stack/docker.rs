use std::process::{Child, Command, Output, Stdio};

use crate::Result;
use crate::messages::stack as messages;

pub const LABEL: &str = "io.acloud.dev";

#[derive(Clone, Copy)]
pub enum Kind {
    Container,
    Volume,
    Network,
}

impl Kind {
    fn word(self) -> &'static str {
        match self {
            Self::Container => "container",
            Self::Volume => "volume",
            Self::Network => "network",
        }
    }

    fn labels(self) -> &'static str {
        match self {
            Self::Container => ".Config.Labels",
            Self::Volume | Self::Network => ".Labels",
        }
    }
}

pub fn run(arguments: &[&str], hidden: &[(&str, &str)]) -> Result<Output> {
    Command::new("docker")
        .args(arguments)
        .envs(hidden.iter().copied())
        .stdin(Stdio::null())
        .output()
        .map_err(|error| not_run(&error))
}

fn not_run(error: &std::io::Error) -> crate::Failure {
    match error.kind() {
        std::io::ErrorKind::NotFound => messages::docker_missing(),
        _ => messages::docker_failed(&error.to_string()),
    }
}

/// What a container writes from now on, until it stops.
pub fn follow(container: &str) -> Result<Child> {
    Command::new("docker")
        .args(["logs", "--follow", "--tail", "0", container])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| not_run(&error))
}

pub fn succeed(arguments: &[&str], hidden: &[(&str, &str)]) -> Result<String> {
    let output = run(arguments, hidden)?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    let shown = String::from_utf8_lossy(&output.stderr);
    Err(messages::docker_failed(shown.trim()))
}

pub fn require() -> Result<()> {
    let asked = run(&["version", "--format", "{{.Server.Version}}"], &[])?;
    if asked.status.success() {
        Ok(())
    } else {
        Err(messages::docker_stopped())
    }
}

pub fn exists(kind: Kind, name: &str, label: &str) -> Result<bool> {
    let format = format!("{{{{index {} \"{LABEL}\"}}}}", kind.labels());
    let found = run(&[kind.word(), "inspect", "--format", &format, name], &[])?;
    if !found.status.success() {
        return Ok(false);
    }
    let owner = String::from_utf8_lossy(&found.stdout);
    if label.split_once('=').map(|(_, value)| value) == Some(owner.trim()) {
        Ok(true)
    } else {
        Err(messages::not_ours(kind.word(), name))
    }
}

pub fn ensure(kind: Kind, name: &str, label: &str) -> Result<()> {
    if exists(kind, name, label)? {
        return Ok(());
    }
    succeed(&[kind.word(), "create", "--label", label, name], &[]).map(drop)
}

pub fn remove(kind: Kind, name: &str) -> Result<()> {
    let mut arguments = vec![kind.word(), "rm"];
    if matches!(kind, Kind::Container) {
        arguments.push("--force");
    }
    arguments.push(name);
    succeed(&arguments, &[]).map(drop)
}

pub fn gateway(network: &str) -> Result<String> {
    let format = "{{(index .IPAM.Config 0).Gateway}}";
    let found = succeed(&["network", "inspect", "--format", format, network], &[])?;
    Ok(found.trim().to_owned())
}

pub fn pull_if_missing(image: &str) -> Result<()> {
    if run(&["image", "inspect", image], &[])?.status.success() {
        return Ok(());
    }
    println!("Loading {image} ...");
    if run(&["pull", image], &[])?.status.success() {
        Ok(())
    } else {
        Err(messages::image_unavailable(image))
    }
}

pub fn require_version(image: &str) -> Result<()> {
    let format = "{{index .Config.Labels \"org.opencontainers.image.version\"}}";
    let found = succeed(&["image", "inspect", "--format", format, image], &[])?;
    let wanted = image
        .rsplit_once(':')
        .map(|(_, tag)| tag)
        .unwrap_or_default();
    if is_version(found.trim(), wanted) {
        Ok(())
    } else {
        Err(messages::image_version(image, found.trim(), wanted))
    }
}

fn is_version(label: &str, tag: &str) -> bool {
    label.strip_prefix('v').unwrap_or(label) == tag
}

#[cfg(test)]
mod tests {
    use super::is_version;

    #[test]
    fn the_label_of_a_release_is_its_tag_with_a_v() {
        assert!(is_version("v0.7.1", "0.7.1"));
        assert!(is_version("0.7.1", "0.7.1"));
        assert!(!is_version("v0.6.0", "0.7.1"));
        assert!(!is_version("", "0.7.1"));
    }
}
