//! What assistants may do for a person. A module marked
//! [`tools`](macro@crate::tools) holds the functions.
//!
//! A tool runs as the person the assistant works for, so it can do what they
//! can and nothing more.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::{Error, ErrorKind, Result, db, log};

const MAX_INPUT: usize = 64 * 1024;

/// What a tool answers: words for the assistant to read, and data if it helps.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Outcome {
    pub text: String,
    pub data: Option<Value>,
}

impl Outcome {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            data: None,
        }
    }

    /// The same answer in a form a program can read.
    pub fn data(mut self, data: &impl Serialize) -> Result<Self> {
        self.data = Some(serde_json::to_value(data).map_err(Error::internal)?);
        Ok(self)
    }
}

impl From<String> for Outcome {
    fn from(text: String) -> Self {
        Self::new(text)
    }
}

impl From<&str> for Outcome {
    fn from(text: &str) -> Self {
        Self::new(text)
    }
}

impl From<()> for Outcome {
    fn from((): ()) -> Self {
        Self::new("Done.")
    }
}

/// A value a tool can take.
#[diagnostic::on_unimplemented(
    message = "a tool cannot take `{Self}`",
    note = "use String, bool, a whole number, f64 or Uuid, or Option or Vec of these"
)]
pub trait Argument: DeserializeOwned {
    #[doc(hidden)]
    const SCHEMA: &'static str;
}

macro_rules! argument {
    ($schema:literal: $($kind:ty),+) => {
        $(impl Argument for $kind {
            const SCHEMA: &'static str = $schema;
        })+
    };
}

argument!(r#"{"type":"string"}"#: String);
argument!(r#"{"type":"string","format":"uuid"}"#: crate::Uuid);
argument!(r#"{"type":"boolean"}"#: bool);
argument!(r#"{"type":"integer"}"#: i32, i64);
argument!(r#"{"type":"integer","minimum":0}"#: u32);
argument!(r#"{"type":"number"}"#: f64);

impl<T: Argument> Argument for Option<T> {
    const SCHEMA: &'static str = T::SCHEMA;
}

impl<T: Argument> Argument for Vec<T> {
    const SCHEMA: &'static str = T::SCHEMA;
}

/// The values of one call, taken out by name.
#[doc(hidden)]
pub struct Input(Map<String, Value>);

impl Input {
    pub fn read(text: &str, names: &[&str]) -> Result<Self> {
        if text.len() > MAX_INPUT {
            return Err(Error::invalid("the input is larger than 64 KiB"));
        }
        let values: Map<String, Value> =
            serde_json::from_str(text).map_err(|_| Error::invalid("the input is not an object"))?;
        match values.keys().find(|key| !names.contains(&key.as_str())) {
            Some(unknown) => Err(Error::invalid(format!("there is no input {unknown}"))),
            None => Ok(Self(values)),
        }
    }

    pub fn take<T: Argument>(&mut self, name: &str, optional: bool) -> Result<T> {
        let value = match self.0.remove(name) {
            Some(value) => value,
            None if optional => Value::Null,
            None => return Err(Error::invalid(format!("{name} is missing"))),
        };
        serde_json::from_value(value).map_err(|error| Error::invalid(format!("{name}: {error}")))
    }
}

/// Runs a tool like a request, one that only reads if `read_only`.
#[doc(hidden)]
pub fn run<T: Into<Outcome>>(read_only: bool, work: impl FnOnce() -> Result<T>) -> Result<Outcome> {
    #[cfg(not(target_family = "wasm"))]
    let _reading = crate::host::reading_tool(read_only);
    let outcome = db::run(read_only, work).map(Into::into);
    if let Err(error) = &outcome
        && let Some(detail) = error.detail()
    {
        log::write(log::Level::Error, "a tool failed", &[("detail", detail)]);
    }
    outcome
}

#[doc(hidden)]
pub fn unknown() -> Error {
    Error::new(ErrorKind::NotFound, "there is no tool of this name")
}
