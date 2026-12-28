//! What a build works with, and what stays ready between two builds.

use std::process::{Command, Stdio};

use super::{Profile, report};
use crate::{Failure, Result, messages, page};

/// Who reads what the compiler says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Voice {
    Whole,
    FirstMistake,
}

pub struct Bench {
    pub(super) profile: Profile,
    voice: Voice,
    pub(super) page: page::Workplace,
}

impl Bench {
    fn new(profile: Profile, voice: Voice) -> Self {
        Self {
            profile,
            voice,
            page: page::Workplace::default(),
        }
    }

    /// For what is handed out: small and fast to run.
    pub fn release() -> Self {
        Self::new(Profile::Release, Voice::Whole)
    }

    /// For everything that is only looked at: fast to build.
    pub fn quick() -> Self {
        Self::new(Profile::Quick, Voice::Whole)
    }

    /// For building again and again while the author works.
    pub fn developing() -> Self {
        Self::new(Profile::Quick, Voice::FirstMistake)
    }

    pub(super) fn cargo(&self, cargo: &mut Command) -> Result<()> {
        let cannot = |error| messages::cannot_run("cargo", error);
        if self.voice == Voice::Whole {
            let status = cargo.status().map_err(cannot)?;
            return if status.success() {
                Ok(())
            } else {
                Err(messages::compile_failed())
            };
        }
        let output = cargo.stdin(Stdio::null()).output().map_err(cannot)?;
        if output.status.success() {
            return Ok(());
        }
        let shown = report::condensed(&String::from_utf8_lossy(&output.stderr));
        Err(Failure::new(shown))
    }
}
