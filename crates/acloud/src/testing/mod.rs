//! Runs a plugin as an ordinary program against a real PostgreSQL.
//!
//! The database is real and is created from the migrations of the plugin. The
//! services of the server, sharing and other plugins have simple stand-ins, see
//! [`StandIns`]. They show what your plugin asks for; the server decides rights,
//! limits and delivery more strictly.

mod database;
mod handlers;
mod host;
mod raw;
mod sharing;
mod stand_ins;

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use serde::Serialize;

use crate::host::{Installed, SettingValue, install};
use crate::http::{self, Method, Request, Response};
use crate::{Actor, Error, Result};

use database::Database;
use host::{PostgresHost, State};
use stand_ins::{Local, Shared};

pub use stand_ins::{QueuedJob, StandIns};

/// A plugin with an empty database.
pub struct TestApp {
    state: Rc<RefCell<State>>,
    database: Database,
    stand_ins: Shared,
}

impl TestApp {
    /// Creates a database from the migrations in `plugin_dir`.
    ///
    /// Needs `DATABASE_URL` to name a PostgreSQL user who may create databases.
    pub fn start(plugin_dir: impl AsRef<Path>) -> Result<Self> {
        let database = Database::create(plugin_dir.as_ref())?;
        let client = database.connect()?;
        let actor = Actor {
            id: "1".to_owned(),
            name: "Test user".to_owned(),
            language: None,
            time_zone: None,
            is_service: false,
        };
        let state = Rc::new(RefCell::new(State::new(client, actor)));
        Ok(Self {
            state,
            database,
            stand_ins: Shared::default(),
        })
    }

    fn installed(&self) -> Installed {
        install(Box::new(PostgresHost {
            state: self.state.clone(),
            services: Local(self.stand_ins.clone()),
        }))
    }

    /// Makes the following requests come from this user.
    pub fn sign_in(&mut self, id: &str, name: &str) {
        let mut state = self.state.borrow_mut();
        state.actor.id = id.to_owned();
        state.actor.name = name.to_owned();
    }

    pub fn set_setting(&mut self, name: &str, value: SettingValue) {
        let mut state = self.state.borrow_mut();
        state.settings.insert(name.to_owned(), value);
    }

    /// What the plugin wrote to the log so far.
    pub fn log(&self) -> Vec<String> {
        self.state.borrow().log.clone()
    }

    /// Runs code the way a request does: saved on success, undone on error.
    pub fn run<T>(&mut self, work: impl FnOnce() -> Result<T>) -> Result<T> {
        let _installed = self.installed();
        crate::db::run(false, work)
    }

    /// Sends a request to a route.
    pub fn send(&mut self, method: Method, address: &str, body: Vec<u8>) -> Response {
        let (path, query) = address.split_once('?').unwrap_or((address, ""));
        let request = Request {
            method,
            path: path.to_owned(),
            query: query.to_owned(),
            headers: Vec::new(),
            body,
        };
        let _installed = self.installed();
        http::handle(request)
    }

    pub fn get(&mut self, address: &str) -> Response {
        self.send(Method::Get, address, Vec::new())
    }

    pub fn delete(&mut self, address: &str) -> Response {
        self.send(Method::Delete, address, Vec::new())
    }

    pub fn post(&mut self, address: &str, body: &impl Serialize) -> Response {
        self.send_json(Method::Post, address, body)
    }

    pub fn put(&mut self, address: &str, body: &impl Serialize) -> Response {
        self.send_json(Method::Put, address, body)
    }

    pub fn patch(&mut self, address: &str, body: &impl Serialize) -> Response {
        self.send_json(Method::Patch, address, body)
    }

    fn send_json(&mut self, method: Method, address: &str, body: &impl Serialize) -> Response {
        match serde_json::to_vec(body) {
            Ok(body) => self.send(method, address, body),
            Err(error) => {
                let message = Error::internal(error).to_string();
                Response::new(500, "text/plain", message)
            }
        }
    }

    /// The name of the database, gone when this value is dropped.
    pub fn database_name(&self) -> &str {
        self.database.name()
    }
}

impl Response {
    /// The body read as JSON.
    pub fn json(&self) -> Result<serde_json::Value> {
        Ok(serde_json::from_slice(&self.body)?)
    }
}
