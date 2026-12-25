//! Calls between plugins. The code that uses this is generated.

use std::panic::Location;

use crate::{Error, ErrorKind, Result, db, host, log};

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

/// Whether another plugin is installed and switched on, without calling it. Ask
/// before you offer something only that plugin can do.
///
/// It answers for plugins this one was built with, after `acloud-plugin add` with
/// `--optional`, or whose events it hears. For any other plugin it is an error.
///
/// A plugin that is there can still answer `Unavailable`, for example when its
/// functions have another shape. In a test, a plugin is there as soon as
/// `stand_ins().peer` stands in for one of its functions.
#[track_caller]
pub fn is_installed(plugin: &str) -> Result<bool> {
    let location = Location::caller();
    host::is_installed(plugin).map_err(|fault| Error::from_fault(fault, location))
}

/// Runs a function other plugins call, with the same transaction rules as a route.
pub fn provide<T>(work: impl FnOnce() -> Result<T>) -> Result<T, Failure> {
    db::run(false, work).map_err(Failure::from_error)
}

/// What a test put in place of this function. `None` inside the server.
#[cfg(target_family = "wasm")]
#[inline]
pub fn stand_in<A, R>(_name: &str, _arguments: impl FnOnce() -> A) -> Option<Result<R>> {
    None
}

#[cfg(not(target_family = "wasm"))]
#[track_caller]
pub fn stand_in<A: 'static, R: 'static>(
    name: &str,
    arguments: impl FnOnce() -> A,
) -> Option<Result<R>> {
    let location = Location::caller();
    let found = host::peer(name)?;
    if let Err(error) = db::before_call(name, location) {
        return Some(Err(error));
    }
    if let Err(fault) = host::count_plugin_call() {
        return Some(Err(Error::from_fault(fault, location)));
    }
    Some(match found.downcast_ref::<Box<dyn Fn(A) -> Result<R>>>() {
        Some(answer) => answer(arguments()),
        None => Err(Error::internal(format_args!(
            "the stand-in for {name} takes {} and returns {}",
            std::any::type_name::<A>(),
            std::any::type_name::<R>()
        ))),
    })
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
        "{location}: in local tests, say what {name} answers with stand_ins().peer"
    )))
}
