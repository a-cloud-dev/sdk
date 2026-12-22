//! Calls between plugins. The code that uses this is generated.

use std::panic::Location;

use crate::{Error, ErrorKind, Result, db, log};

/// An expected failure as it travels between plugins.
#[derive(Debug)]
pub enum Failure {
    NotFound,
    Denied,
    Invalid(String),
    Conflict(String),
    Limit(String),
    Unavailable,
}

impl Failure {
    /// The error the caller of another plugin gets.
    pub fn into_error(self) -> Error {
        match self {
            Self::NotFound => Error::not_found(),
            Self::Denied => Error::denied(),
            Self::Invalid(message) => Error::invalid(message),
            Self::Conflict(message) => Error::conflict(message),
            Self::Limit(message) => Error::new(ErrorKind::Limit, message),
            Self::Unavailable => Error::of(ErrorKind::Unavailable),
        }
    }

    fn from_error(error: Error) -> Self {
        if let Some(detail) = error.detail() {
            log::write(log::Level::Error, "a call failed", &[("detail", detail)]);
        }
        let message = error.message().to_owned();
        match error.kind() {
            ErrorKind::NotFound => Self::NotFound,
            ErrorKind::Denied => Self::Denied,
            ErrorKind::Invalid => Self::Invalid(message),
            ErrorKind::Conflict => Self::Conflict(message),
            ErrorKind::Limit => Self::Limit(message),
            ErrorKind::Unavailable | ErrorKind::Internal => Self::Unavailable,
        }
    }
}

/// Runs a function other plugins call, with the same transaction rules as a route.
pub fn provide<T>(work: impl FnOnce() -> Result<T>) -> Result<T, Failure> {
    db::run(false, work).map_err(Failure::from_error)
}

/// Calls another plugin. `call` only runs inside the server.
#[track_caller]
pub fn call<T>(name: &str, call: impl FnOnce() -> Result<T>) -> Result<T> {
    let location = Location::caller();
    db::before_call(name, location)?;
    if cfg!(target_family = "wasm") {
        return call();
    }
    Err(Error::of(ErrorKind::Unavailable).with_detail(format!(
        "{location}: {name} cannot be called in local tests yet"
    )))
}
