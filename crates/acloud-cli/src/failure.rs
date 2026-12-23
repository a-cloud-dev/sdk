use std::fmt;

/// A problem and, where there is one, what to do about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub problem: String,
    pub fix: Option<String>,
    /// Trying the same again a little later may well work.
    pub passing: bool,
}

pub type Result<T> = std::result::Result<T, Failure>;

impl Failure {
    pub fn new(problem: impl Into<String>) -> Self {
        Self {
            problem: problem.into(),
            fix: None,
            passing: false,
        }
    }

    pub fn with_fix(problem: impl Into<String>, fix: impl Into<String>) -> Self {
        Self {
            problem: problem.into(),
            fix: Some(fix.into()),
            passing: false,
        }
    }

    pub fn passing(mut self, passing: bool) -> Self {
        self.passing = passing;
        self
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.problem)?;
        match &self.fix {
            Some(fix) => write!(f, "\n{fix}"),
            None => Ok(()),
        }
    }
}

impl std::error::Error for Failure {}
