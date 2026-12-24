//! A stand-in for the server: it runs a built plugin, records what the plugin asks
//! for and answers with prepared rows. It checks what the SDK sends, not what the
//! server does with it.

mod chat;
mod collections;
mod host;
mod mail;
mod plugin;
mod services;
pub mod wit;

pub use host::{Database, Journal, bindings::acloud::platform::sql::Value};
pub use plugin::{Answer, Plugin, Spent};
pub use wasmtime::component::Val;
