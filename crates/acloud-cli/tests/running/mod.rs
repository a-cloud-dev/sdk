//! Running `acloud-plugin dev` against a real a.cloud, and signing in to it.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use acloud_cli::dev::session::{Cookies, Session};
use serde_json::json;

use super::common::{TestResult, Workshop};

pub const SERVER: &str = "http://127.0.0.1:4040";
pub const PATIENCE: Duration = Duration::from_secs(600);
const LEAVE: Duration = Duration::from_secs(15);

pub struct Stopped(pub Child);

impl Drop for Stopped {
    /// Asks first, so that `dev` can stop the server it started.
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(None)) {
            return;
        }
        let id = self.0.id().to_string();
        let asked = Command::new("kill").args(["-INT", &id]).status();
        let started = Instant::now();
        while asked.is_ok() && started.elapsed() < LEAVE {
            if !matches!(self.0.try_wait(), Ok(None)) {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub fn signed_in(password: &str) -> Result<Session, Box<dyn std::error::Error>> {
    signed_in_at(SERVER, password)
}

pub fn signed_in_at(server: &str, password: &str) -> Result<Session, Box<dyn std::error::Error>> {
    let mut session = Session::new(server, Cookies::new());
    let started = Instant::now();
    while session.get("/up").is_err() {
        if started.elapsed() > PATIENCE {
            return Err("the server did not start".into());
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    session.get("/login")?;
    let body = json!({ "login": "admin", "password": password, "remember": false });
    let answer = session.post("/login", &body)?;
    assert!(answer.is_done(), "{} {}", answer.status, answer.reason());
    session.confirms_with(password);
    Ok(session)
}

/// Passes a variable of the tests on, if it is set.
fn given(name: &'static str, from: &str) -> Option<(&'static str, String)> {
    Some((name, std::env::var(from).ok()?))
}

/// The a.cloud named by ACLOUD_BINARY, or the one built in ACLOUD_SOURCE.
pub fn program() -> Result<String, std::env::VarError> {
    std::env::var("ACLOUD_BINARY").or_else(|_| {
        let source = std::env::var("ACLOUD_SOURCE")?;
        Ok(format!("{source}/target/debug/acloud"))
    })
}

pub struct Developing {
    process: Stopped,
    lines: Receiver<String>,
}

fn forward(source: impl std::io::Read + Send + 'static, to: std::sync::mpsc::Sender<String>) {
    std::thread::spawn(move || {
        for line in BufReader::new(source).lines().map_while(Result::ok) {
            println!("dev: {line}");
            if to.send(line).is_err() {
                break;
            }
        }
    });
}

impl Developing {
    pub fn start(workshop: &Workshop, plugin: &str, arguments: &[&str]) -> std::io::Result<Self> {
        Self::start_with(workshop, plugin, arguments, &[("ACLOUD_DEV_PORT", "4040")])
    }

    pub fn start_with(
        workshop: &Workshop,
        plugin: &str,
        arguments: &[&str],
        variables: &[(&str, &str)],
    ) -> std::io::Result<Self> {
        let mut child = Command::new(env!("CARGO_BIN_EXE_acloud-plugin"))
            .args(arguments)
            .current_dir(workshop.root.join(plugin))
            .env("CARGO_TARGET_DIR", workshop.root.join("../plugins"))
            .env("CARGO_BUILD_JOBS", "2")
            .env("ACLOUD_CONFIG_DIR", workshop.config())
            .env("ACLOUD_DEV_PREFIX", "acloud-dev-test-")
            .envs(variables.iter().copied())
            .envs(given("DATABASE_URL", "ACLOUD_TEST_SERVER_DATABASE"))
            .envs(given("APP_BASE_PATH", "ACLOUD_TEST_SERVER_HOME"))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let (sender, lines) = channel();
        if let Some(out) = child.stdout.take() {
            forward(out, sender.clone());
        }
        if let Some(errors) = child.stderr.take() {
            forward(errors, sender);
        }
        Ok(Self {
            process: Stopped(child),
            lines,
        })
    }

    pub fn until(&self, part: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let mut seen = Vec::new();
        loop {
            let line = self.lines.recv_timeout(PATIENCE)?;
            let is_it = line.contains(part);
            let failed = line.starts_with("error") && part != "keeps running";
            seen.push(line);
            if failed && !is_it {
                return Err(format!("dev failed: {seen:#?}").into());
            }
            if is_it {
                return Ok(seen);
            }
        }
    }

    /// Stops it as Ctrl-C does, which is no mistake to tell of.
    pub fn interrupt(mut self) -> TestResult {
        while self.lines.try_recv().is_ok() {}
        let id = self.process.0.id().to_string();
        Command::new("kill").args(["-INT", &id]).status()?;
        let said = self.until("Stopped.")?;
        let is_mistake = |line: &String| line.starts_with("error");
        assert!(!said.iter().any(is_mistake), "{said:#?}");
        assert!(self.process.0.wait()?.success());
        Ok(())
    }
}
