mod common;

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::process::{Command, Output};

use common::{TestResult, Workshop};

const PREFIX: &str = "acloud-dev-test-";
const PLUGINS: [&str; 2] = ["notes", "other"];

fn docker(arguments: &[&str]) -> std::io::Result<Output> {
    Command::new("docker").args(arguments).output()
}

fn said(arguments: &[&str]) -> std::io::Result<String> {
    let output = docker(arguments)?;
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

struct Cleanup;

impl Drop for Cleanup {
    fn drop(&mut self) {
        for plugin in PLUGINS {
            let name = format!("{PREFIX}{plugin}");
            for container in ["db", "server"] {
                let _ = docker(&["rm", "--force", &format!("{name}-{container}")]);
            }
            for volume in ["data", "db-files"] {
                let _ = docker(&["volume", "rm", &format!("{name}-{volume}")]);
            }
            let _ = docker(&["network", "rm", &name]);
        }
    }
}

fn tests_run_in_a_container_that_is_kept(workshop: &Workshop) -> TestResult {
    workshop.succeed("", &["new", "notes"]);
    workshop.succeed("notes", &["test"]);
    let name = format!("{PREFIX}notes-db");
    let first = said(&["container", "inspect", "--format", "{{.Id}}", &name])?;
    assert!(!first.is_empty(), "no container");
    let published = said(&["port", &name, "5432"])?;
    assert!(published.starts_with("127.0.0.1:"), "{published}");
    workshop.succeed("notes", &["test"]);
    assert_eq!(
        said(&["container", "inspect", "--format", "{{.Id}}", &name])?,
        first
    );
    assert!(docker(&["stop", &name])?.status.success());
    workshop.succeed("notes", &["test"]);
    Ok(())
}

fn a_container_reaches_this_computer() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut first = String::new();
            let _ = BufReader::new(&stream).read_line(&mut first);
            let _ = stream.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 7\r\nConnection: close\r\n\r\nreached",
            );
        }
    });
    let database = format!("{PREFIX}notes-db");
    let address = format!("http://host.docker.internal:{port}/index.json");
    let fetched = said(&[
        "exec", &database, "wget", "-q", "-O", "-", "-T", "10", &address,
    ])?;
    assert_eq!(fetched, "reached");
    Ok(())
}

fn what_is_not_ours_is_left_alone(workshop: &Workshop) -> TestResult {
    let volume = format!("{PREFIX}other-db-files");
    assert!(docker(&["volume", "create", &volume])?.status.success());
    workshop.succeed("", &["new", "other"]);
    let refused = workshop.refuse("other", &["test"]);
    assert!(refused.contains("did not create"), "{refused}");
    let refused = workshop.refuse("other", &["dev", "--fresh"]);
    assert!(refused.contains("did not create"), "{refused}");
    assert_eq!(
        said(&[
            "volume",
            "ls",
            "--quiet",
            "--filter",
            &format!("name={volume}")
        ])?,
        volume
    );
    Ok(())
}

fn a_missing_image_is_said_plainly(workshop: &Workshop) -> TestResult {
    let output = Command::new(env!("CARGO_BIN_EXE_acloud-plugin"))
        .args(["dev", "--fresh"])
        .current_dir(workshop.root.join("notes"))
        .env("ACLOUD_CONFIG_DIR", workshop.config())
        .env("ACLOUD_DEV_PREFIX", PREFIX)
        .env("ACLOUD_DEV_IMAGE", "localhost:1/acloud-dev-test-missing:1")
        .output()?;
    let shown = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(shown.contains("cannot be loaded"), "{shown}");
    let running = said(&["ps", "--quiet", "--filter", &format!("name={PREFIX}")])?;
    assert_eq!(running, "", "something was left running");
    let volumes = said(&[
        "volume",
        "ls",
        "--quiet",
        "--filter",
        &format!("name={PREFIX}notes"),
    ])?;
    assert_eq!(volumes, "", "--fresh kept a volume");
    Ok(())
}

#[test]
#[ignore = "needs Docker; creates and removes things named acloud-dev-test-"]
fn the_containers_of_the_tool() -> TestResult {
    let workshop = Workshop::new("containers")?;
    let _cleanup = Cleanup;
    tests_run_in_a_container_that_is_kept(&workshop)?;
    a_container_reaches_this_computer()?;
    what_is_not_ours_is_left_alone(&workshop)?;
    a_missing_image_is_said_plainly(&workshop)
}
