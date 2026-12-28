//! The `acloud-plugin` command: create, build, check, test, run and publish plugins.

pub mod add;
pub mod api;
mod available;
pub mod build;
pub mod commands;
pub mod compat;
pub mod declared;
pub mod described;
pub mod dev;
pub mod events;
pub mod facts;
pub mod failure;
pub mod finished;
pub mod index;
mod key_names;
pub mod keys;
mod licences;
pub mod listing;
pub mod manifest;
pub mod messages;
pub mod new;
pub mod openers;
mod origin;
pub mod outgoing;
pub mod package;
mod page;
pub mod project;
pub mod publish;
pub mod review;
pub mod schema;
pub mod stack;
pub mod stop;
pub mod surfaces;
pub mod tools;
pub mod user;

pub use failure::{Failure, Result};
