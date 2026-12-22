#![allow(dead_code)]

pub mod database;
pub mod pair;

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub type TestResult = Result<(), Box<dyn Error>>;

/// A folder of plugins, created and built with the real command.
pub struct Workshop {
    pub root: PathBuf,
    pub drafts: bool,
}

fn shared_target() -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join("plugins")
}

impl Workshop {
    pub fn new(name: &str) -> std::io::Result<Self> {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        if root.exists() {
            std::fs::remove_dir_all(&root)?;
        }
        std::fs::create_dir_all(&root)?;
        Ok(Self {
            root,
            drafts: false,
        })
    }

    pub fn config(&self) -> PathBuf {
        self.root.join(".acloud")
    }

    pub fn run(&self, folder: &str, arguments: &[&str]) -> std::io::Result<Output> {
        let mut command = Command::new(env!("CARGO_BIN_EXE_acloud-plugin"));
        if self.drafts {
            command.env("ACLOUD_DRAFTS", "1");
        }
        command
            .args(arguments)
            .current_dir(self.root.join(folder))
            .env("CARGO_TARGET_DIR", shared_target())
            .env("ACLOUD_CONFIG_DIR", self.config())
            .env("ACLOUD_DEV_PREFIX", "acloud-dev-test-")
            .env_remove("ACLOUD_SDK")
            .output()
    }

    /// Runs the command and returns what it printed, failing loudly otherwise.
    pub fn succeed(&self, folder: &str, arguments: &[&str]) -> String {
        match self.run(folder, arguments) {
            Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).into(),
            Ok(out) => panic!(
                "acloud {arguments:?} in {folder} failed:\n{}",
                String::from_utf8_lossy(&out.stderr)
            ),
            Err(error) => panic!("acloud did not start: {error}"),
        }
    }

    /// Runs the command and returns why it failed.
    pub fn refuse(&self, folder: &str, arguments: &[&str]) -> String {
        match self.run(folder, arguments) {
            Ok(out) if !out.status.success() => String::from_utf8_lossy(&out.stderr).into(),
            Ok(_) => panic!("acloud {arguments:?} in {folder} unexpectedly worked"),
            Err(error) => panic!("acloud did not start: {error}"),
        }
    }

    /// `acloud-plugin new`, with the given source instead of the example.
    pub fn plugin(&self, name: &str, source: &str) -> std::io::Result<PathBuf> {
        self.succeed("", &["new", name]);
        let folder = self.root.join(name);
        std::fs::remove_dir_all(folder.join("migrations"))?;
        std::fs::remove_dir_all(folder.join("tests"))?;
        std::fs::write(folder.join("src/lib.rs"), source)?;
        Ok(folder)
    }

    /// For a plugin that uses what a.cloud does not offer yet.
    pub fn allow_drafts(&mut self, folder: &str) -> std::io::Result<()> {
        self.drafts = true;
        let manifest = self.root.join(folder).join("Cargo.toml");
        let text = std::fs::read_to_string(&manifest)?;
        let drafted = text.replacen("\" }", "\", features = [\"drafts\"] }", 1);
        std::fs::write(manifest, drafted)
    }

    pub fn component(&self, folder: &str) -> std::io::Result<Vec<u8>> {
        std::fs::read(self.root.join(folder).join("target/acloud/component.wasm"))
    }

    pub fn file(&self, path: &str) -> std::io::Result<String> {
        std::fs::read_to_string(self.root.join(path))
    }
}
