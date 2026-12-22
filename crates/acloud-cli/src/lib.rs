//! The `acloud` command: create, build, check, test and package plugins.

pub mod add;
pub mod api;
pub mod build;
pub mod commands;
pub mod facts;
pub mod failure;
pub mod listing;
pub mod manifest;
pub mod messages;
pub mod new;
pub mod package;
pub mod project;
pub mod schema;

pub use failure::{Failure, Result};
