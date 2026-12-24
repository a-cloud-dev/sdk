//! What the server offers to a plugin. Authors do not call this directly.
//!
//! Outside the server the functions go to a [`Host`], which tests install.

#[cfg(not(target_family = "wasm"))]
mod chat;
#[cfg(not(target_family = "wasm"))]
mod collections;
#[cfg(not(target_family = "wasm"))]
mod mail;
#[cfg(not(target_family = "wasm"))]
mod native;
#[cfg(not(target_family = "wasm"))]
mod part;
#[cfg(not(target_family = "wasm"))]
mod services;
#[cfg(target_family = "wasm")]
mod wasm;

#[cfg(not(target_family = "wasm"))]
pub use chat::Chatting;
#[cfg(not(target_family = "wasm"))]
pub(crate) use chat::*;
#[cfg(not(target_family = "wasm"))]
pub use collections::Collections;
#[cfg(not(target_family = "wasm"))]
pub(crate) use collections::*;
#[cfg(not(target_family = "wasm"))]
pub use mail::Mailing;
#[cfg(not(target_family = "wasm"))]
pub(crate) use mail::*;
#[cfg(not(target_family = "wasm"))]
pub(crate) use native::*;
#[cfg(not(target_family = "wasm"))]
pub use native::{Host, Installed, install};
#[cfg(not(target_family = "wasm"))]
pub use part::Connections;
#[cfg(not(target_family = "wasm"))]
pub(crate) use part::*;
#[cfg(not(target_family = "wasm"))]
pub use services::Services;
#[cfg(not(target_family = "wasm"))]
pub(crate) use services::*;
#[cfg(target_family = "wasm")]
pub(crate) use wasm::*;
#[cfg(target_family = "wasm")]
pub use wasm::{Kind, Value};

/// Why the server refused a call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum FaultKind {
    Denied,
    NotFound,
    Invalid,
    Conflict,
    Limit,
    Unavailable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Fault {
    pub kind: FaultKind,
    pub message: String,
}

impl Fault {
    pub fn new(kind: FaultKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

#[derive(Clone, Debug, Default)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Rows {
    pub rows: Vec<Vec<crate::Value>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum SettingValue {
    Text(String),
    Integer(i64),
    Boolean(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
}
