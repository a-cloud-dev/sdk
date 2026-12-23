use std::borrow::Cow;
use std::fmt;
use std::panic::Location;

use crate::host::{Fault, FaultKind};

/// What went wrong. Decides the status a caller sees.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum ErrorKind {
    /// Status 404.
    NotFound,
    /// Status 403.
    Denied,
    /// Status 422.
    Invalid,
    /// Status 409.
    Conflict,
    /// Status 429.
    Limit,
    /// Status 503.
    Unavailable,
    /// Status 500.
    Internal,
}

impl ErrorKind {
    /// The HTTP status of this kind.
    pub fn status(self) -> u16 {
        match self {
            Self::NotFound => 404,
            Self::Denied => 403,
            Self::Invalid => 422,
            Self::Conflict => 409,
            Self::Limit => 429,
            Self::Unavailable => 503,
            Self::Internal => 500,
        }
    }

    fn standard_message(self) -> &'static str {
        match self {
            Self::NotFound => "not found",
            Self::Denied => "not allowed",
            Self::Invalid => "the request cannot be processed",
            Self::Conflict => "this already exists or was changed by someone else",
            Self::Limit => "too much at once, try again with less",
            Self::Unavailable => "try again later",
            Self::Internal => "something went wrong",
        }
    }
}

/// The one error of a plugin.
///
/// The message is shown to the caller. Details of failures inside the server
/// are only written to the log. Any standard error converts with `?` into an
/// internal error.
pub struct Error {
    kind: ErrorKind,
    message: Cow<'static, str>,
    detail: Option<String>,
}

/// The result of everything in a plugin.
pub type Result<T, E = Error> = std::result::Result<T, E>;

impl Error {
    /// An error whose message the caller sees.
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: Cow::Owned(message.into()),
            detail: None,
        }
    }

    pub fn not_found() -> Self {
        Self::of(ErrorKind::NotFound)
    }

    pub fn denied() -> Self {
        Self::of(ErrorKind::Denied)
    }

    pub fn invalid(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Invalid, message)
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Conflict, message)
    }

    /// An internal error. The text goes to the log, never to the caller.
    pub fn internal(detail: impl fmt::Display) -> Self {
        Self::of(ErrorKind::Internal).with_detail(detail.to_string())
    }

    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// The message the caller sees.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// What is written to the log, if anything.
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }

    pub(crate) fn of(kind: ErrorKind) -> Self {
        Self {
            kind,
            message: Cow::Borrowed(kind.standard_message()),
            detail: None,
        }
    }

    pub(crate) fn with_detail(mut self, detail: String) -> Self {
        self.detail = Some(detail);
        self
    }

    pub(crate) fn from_fault(fault: Fault, location: &Location<'_>) -> Self {
        let kind = match fault.kind {
            FaultKind::Denied => ErrorKind::Denied,
            FaultKind::NotFound => ErrorKind::NotFound,
            FaultKind::Invalid => ErrorKind::Invalid,
            FaultKind::Conflict => ErrorKind::Conflict,
            FaultKind::Limit => ErrorKind::Limit,
            FaultKind::Unavailable => ErrorKind::Unavailable,
        };
        Self::of(kind).with_detail(format!("{location}: {}", fault.message))
    }
}

/// Turns the answer of the server into the result of the line that asked.
pub(crate) fn at<T>(answer: Result<T, Fault>, location: &Location<'_>) -> Result<T> {
    answer.map_err(|fault| Error::from_fault(fault, location))
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.kind, self.message)?;
        match &self.detail {
            Some(detail) => write!(f, " ({detail})"),
            None => Ok(()),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl<E: std::error::Error> From<E> for Error {
    fn from(error: E) -> Self {
        Self::internal(error)
    }
}
