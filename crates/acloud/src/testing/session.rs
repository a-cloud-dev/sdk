//! Another connection to the database of a `TestApp`, for tests of what
//! happens when two requests run at the same time.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::host::SettingValue;
use crate::{Actor, Result};

use super::TestApp;
use super::database::Address;

/// May be sent to another thread and opened there.
pub struct Session {
    pub(super) address: Address,
    pub(super) plugin: PathBuf,
    pub(super) actor: Actor,
    pub(super) settings: BTreeMap<String, SettingValue>,
}

impl Session {
    /// A `TestApp` on the same database, signed in as the same user. Its
    /// stand-ins are its own and start empty.
    pub fn open(&self) -> Result<TestApp> {
        let database = self.address.borrowed();
        let app = TestApp::on(database, &self.plugin, self.actor.clone())?;
        app.state.borrow_mut().settings = self.settings.clone();
        Ok(app)
    }
}

impl TestApp {
    /// A second session, to use on another thread while this one is busy.
    pub fn session(&self) -> Session {
        let state = self.state.borrow();
        Session {
            address: self.database.address(),
            plugin: self.plugin.clone(),
            actor: state.actor.clone(),
            settings: state.settings.clone(),
        }
    }
}
