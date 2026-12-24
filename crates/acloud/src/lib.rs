//! Write a.cloud plugins with ordinary Rust functions.
//!
//! A plugin declares tables with [`Table`](derive@Table), answers requests with
//! the route attributes [`get`], [`post`], [`put`], [`patch`] and [`delete`],
//! and returns [`Result`] everywhere.

#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate self as acloud;

pub mod blobs;
pub mod calls;
pub mod chat;
pub mod collections;
pub mod db;
pub mod directory;
mod error;
pub mod events;
mod facts;
pub mod fetch;
pub mod files;
mod handler;
pub mod host;
pub mod http;
mod identity;
pub mod jobs;
pub mod live;
pub mod log;
pub mod mail;
mod meta;
pub mod notifications;
pub mod pages;
pub mod peer;
#[cfg(feature = "drafts")]
pub mod render;
#[cfg(not(feature = "drafts"))]
#[allow(dead_code, unused_imports)]
mod render;
pub mod search;
pub mod secrets;
pub mod serve;
pub mod servers;
pub mod service;
pub mod settings;
pub mod sharing;
pub mod shell;
mod subject;
mod time;
pub mod tools;
mod uuid;
mod value;
pub mod webhooks;

#[cfg(all(feature = "testing", not(target_family = "wasm")))]
#[cfg_attr(not(feature = "drafts"), allow(dead_code, private_interfaces))]
pub mod testing;

pub use acloud_macros::{
    Fields, Settings, Table, agenda, badge, data, delete, event, events, export, get, job, jobs,
    on, pages, patch, port, post, put, resource, search_source, serve, service, shell, step, tools,
    view, webhooks,
};
pub use error::{Error, ErrorKind, Result};
pub use identity::{Actor, Person, me, people};
pub use subject::Subject;
pub use time::Timestamp;
pub use uuid::Uuid;
pub use value::{Field, Id, Kind, Value, Version};

#[doc(hidden)]
pub mod __private {
    pub use crate::facts::{joined, length};
    #[cfg(not(target_family = "wasm"))]
    pub use crate::meta::{DeclaredEvent, DeclaredJob, DeclaredResource, LiveRoom};
    #[cfg(not(target_family = "wasm"))]
    pub use crate::meta::{
        EventHandler, JobHandler, PageHandler, SearchHandler, ServeHandler, ServiceHandler,
        ShellHandler, ToolHandler, WebhookHandler,
    };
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
    pub use crate::events::{Delivery, Event};
    pub use crate::http::{Json, Page, Query, Request, Response};
    pub use crate::settings::Settings;
    pub use crate::sharing::{Grantee, Resource};
    pub use crate::{
        Actor, Error, Fields, Id, Result, Settings, Subject, Table, Timestamp, Uuid, Version, data,
        delete, event, get, log, me, patch, post, put,
    };
}

/// Compiles the examples of the guide.
#[cfg(doctest)]
#[doc = include_str!("../../../guide/contacts.md")]
struct GuideContacts;

#[cfg(doctest)]
#[doc = include_str!("../../../guide/files.md")]
struct GuideFiles;

#[cfg(doctest)]
#[doc = include_str!("../../../guide/outside.md")]
struct GuideOutside;

#[cfg(doctest)]
#[doc = include_str!("../../../guide/mail.md")]
struct GuideMail;

#[cfg(doctest)]
#[doc = include_str!("../../../guide/chat.md")]
struct GuideChat;

#[cfg(doctest)]
#[doc = include_str!("../../../guide/tools.md")]
struct GuideTools;

#[cfg(doctest)]
#[doc = include_str!("../../../guide/paths.md")]
struct GuidePaths;
