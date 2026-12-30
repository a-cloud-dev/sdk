//! Runs a plugin as an ordinary program against a real PostgreSQL.
//!
//! The database is real and is created from the migrations of the plugin. The
//! services of the server, sharing and other plugins have simple stand-ins, see
//! [`StandIns`]. They show what your plugin asks for; the server decides rights,
//! limits and delivery more strictly.

mod calls;
mod connections;
mod database;
mod declared;
mod handlers;
mod host;
mod raw;
mod session;
mod sharing;
mod stand_ins;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use serde::Serialize;

use crate::host::{Installed, SettingValue, install};
use crate::http::{self, Method, Request};
use crate::{Actor, Error, ErrorKind, Result};

use calls::Calls;
use connections::RunningPart;
use database::Database;
use declared::{Declared, package_name};
use host::{PostgresHost, State};
use stand_ins::{Local, Shared};

pub use crate::http::Response;
pub use connections::{Client, Server};
pub use session::Session;
pub use stand_ins::{Certificate, LeftThing, QueuedJob, StandIns, TestMail, TestNames};

const MAX_BODY_BYTES: usize = 256 * 1024;

/// A plugin with an empty database.
pub struct TestApp {
    state: Rc<RefCell<State>>,
    database: Database,
    stand_ins: Shared,
    plugin: PathBuf,
    part: RunningPart,
}

impl TestApp {
    /// Creates a database from the migrations in `plugin_dir`.
    ///
    /// Needs `DATABASE_URL` to name a PostgreSQL user who may create databases.
    pub fn start(plugin_dir: impl AsRef<Path>) -> Result<Self> {
        let database = Database::create(plugin_dir.as_ref())?;
        let actor = Actor {
            id: "1".to_owned(),
            account: Some("1".to_owned()),
            name: "Test user".to_owned(),
            language: None,
            time_zone: None,
            is_service: false,
            is_anonymous: false,
        };
        Self::on(database, plugin_dir.as_ref(), actor)
    }

    fn on(database: Database, plugin_dir: &Path, actor: Actor) -> Result<Self> {
        let stand_ins = Shared::default();
        stand_ins.borrow_mut().declared = Declared::load(plugin_dir)?;
        stand_ins.borrow_mut().plugin = package_name(plugin_dir);
        let client = database.connect()?;
        let state = Rc::new(RefCell::new(State::new(client, actor)));
        let part = RunningPart::new(state.clone(), stand_ins.clone());
        Ok(Self {
            part,
            state,
            database,
            stand_ins,
            plugin: plugin_dir.to_owned(),
        })
    }

    /// The host for one request: its limits start again.
    fn installed(&self) -> Installed {
        self.state.borrow_mut().calls = Calls::default();
        self.stand_ins.borrow_mut().begin_call();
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
        state.actor.language = None;
    }

    /// Makes what runs next be called by this plugin, as
    /// [`caller`](crate::caller) gives it. An empty name is no plugin.
    pub fn called_by(&mut self, plugin: &str) {
        let caller = Some(plugin.to_owned()).filter(|name| !name.is_empty());
        self.state.borrow_mut().caller = caller;
    }

    /// Sets the language the person reads in, such as `de`, as
    /// [`me`](crate::me) gives it. An empty one is not known.
    pub fn set_language(&mut self, code: &str) {
        let language = Some(code.to_owned()).filter(|code| !code.is_empty());
        self.state.borrow_mut().actor.language = language;
    }

    pub fn set_setting(&mut self, name: &str, value: SettingValue) {
        let mut state = self.state.borrow_mut();
        state.settings.insert(name.to_owned(), value);
    }

    /// Sets the public address of the cloud, as
    /// [`cloud_address`](crate::cloud_address) gives it.
    pub fn set_cloud_address(&mut self, address: &str) {
        self.state.borrow_mut().cloud_address = address.to_owned();
    }

    /// What the plugin wrote to the log so far.
    pub fn log(&self) -> Vec<String> {
        self.state.borrow().log.clone()
    }

    /// The platform calls of the last request: every statement, file and
    /// notification is one. A list of many things should cost as many as of one.
    pub fn platform_calls(&self) -> u32 {
        self.state.borrow().calls.platform_count()
    }

    /// Runs code the way a request of a page does that changes something: saved on
    /// success, undone on error.
    pub fn run<T>(&mut self, work: impl FnOnce() -> Result<T>) -> Result<T> {
        let _installed = self.installed();
        self.stand_ins.borrow_mut().is_by_hand = true;
        let outcome = crate::db::run(false, work);
        self.over_limit().map_or(outcome, Err)
    }

    /// The server ends a request that goes over a limit, even if the plugin
    /// goes on.
    fn over_limit(&self) -> Option<Error> {
        let message = self.state.borrow().calls.exceeded()?;
        Some(Error::of(ErrorKind::Limit).with_detail(message.to_owned()))
    }

    /// Sends a request to a route.
    pub fn send(&mut self, method: Method, address: &str, body: Vec<u8>) -> Response {
        if body.len() > MAX_BODY_BYTES {
            let message = "the server takes request bodies up to 256 KiB";
            return Response::new(413, "text/plain", message);
        }
        let (path, query) = address.split_once('?').unwrap_or((address, ""));
        let request = Request {
            method,
            path: path.to_owned(),
            query: query.to_owned(),
            headers: Vec::new(),
            body,
            upload: None,
        };
        let installed = self.installed();
        let mut response = http::handle(request);
        drop(installed);
        if let Some(message) = self.state.borrow().calls.exceeded() {
            return Response::new(500, "text/plain", message);
        }
        let stored = self.stand_ins.borrow();
        let found = response.blob.as_deref().and_then(|id| stored.blob(id));
        if let Some((bytes, _)) = found {
            response.body = bytes.to_vec();
        }
        response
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
