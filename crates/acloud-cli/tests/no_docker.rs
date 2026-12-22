mod common;

use std::process::Command;

use common::{TestResult, Workshop};

#[test]
fn without_docker_one_message_says_what_to_do() -> TestResult {
    let workshop = Workshop::new("no-docker")?;
    workshop.succeed("", &["new", "notes"]);
    for command in ["test", "dev"] {
        let output = Command::new(env!("CARGO_BIN_EXE_acloud-plugin"))
            .arg(command)
            .current_dir(workshop.root.join("notes"))
            .env("ACLOUD_CONFIG_DIR", workshop.config())
            .env("ACLOUD_DEV_PREFIX", "acloud-dev-test-")
            .env("CARGO_TARGET_DIR", workshop.root.join("../plugins"))
            .env("DOCKER_HOST", "unix:///nonexistent/docker.sock")
            .env_remove("DOCKER_CONTEXT")
            .env_remove("DATABASE_URL")
            .env_remove("ACLOUD_BINARY")
            .env("ACLOUD_POSTGRES_BIN", "/nonexistent")
            .output()?;
        let shown = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{command} worked");
        assert!(shown.contains("Docker is not"), "{command}: {shown}");
        assert!(shown.contains("try again"), "{command}: {shown}");
    }
    Ok(())
}
