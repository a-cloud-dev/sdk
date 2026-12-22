//! Write a.cloud plugins with ordinary Rust functions.
//!
//! A plugin declares tables with [`Table`](derive@Table), answers requests with
//! the route attributes [`get`], [`post`], [`put`], [`patch`] and [`delete`],
//! and returns [`Result`] everywhere.

#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate self as acloud;

pub mod db;
mod error;
pub mod host;
pub mod http;
mod identity;
pub mod log;
mod meta;
pub mod peer;
pub mod settings;
pub mod sharing;
mod value;

#[cfg(all(feature = "testing", not(target_family = "wasm")))]
pub mod testing;

pub use acloud_macros::{Settings, Table, data, delete, export, get, patch, post, put};
pub use error::{Error, ErrorKind, Result};
pub use identity::{Actor, Person, me, people};
pub use value::{Field, Id, Kind, Value, Version};

#[doc(hidden)]
pub mod __private {
    pub use crate::meta::{Found, Route};
    pub use inventory;
    pub use serde;
    pub use wit_bindgen;
}

pub use serde;
pub use serde_json;
pub use wit_bindgen;

/// Everything a plugin usually needs.
pub mod prelude {
    pub use crate::db::Table;
    pub use crate::http::{Json, Page, Query, Request, Response};
    pub use crate::settings::Settings;
    pub use crate::sharing::{Grantee, Resource};
    pub use crate::{
        Actor, Error, Id, Result, Settings, Table, Version, data, delete, get, log, me, patch,
        post, put,
    };
}
