//! Another connection to the database of a `TestApp`, for tests of what
//! happens when two requests run at the same time.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::directory::Party;
use crate::host::SettingValue;
use crate::{Actor, Result};

use super::TestApp;
use super::database::Address;
use super::stand_ins::{Accounts, Sharing};

/// May be sent to another thread and opened there.
pub struct Session {
    pub(super) address: Address,
    pub(super) plugin: PathBuf,
    pub(super) actor: Actor,
    pub(super) settings: BTreeMap<String, SettingValue>,
    pub(super) cloud_address: String,
    pub(super) sharing: Sharing,
    pub(super) people: Vec<Party>,
    pub(super) accounts: Accounts,
}

impl Session {
    /// A `TestApp` on the same database, signed in as the same user. It knows
    /// the people and who may do what as they were when the session was made.
    /// Its other stand-ins are its own and start empty.
    pub fn open(&self) -> Result<TestApp> {
        let database = self.address.borrowed();
        let app = TestApp::on(database, &self.plugin, self.actor.clone())?;
        app.state.borrow_mut().settings = self.settings.clone();
        app.state
            .borrow_mut()
            .cloud_address
            .clone_from(&self.cloud_address);
        let mut stand_ins = app.stand_ins.borrow_mut();
        stand_ins.sharing = self.sharing.clone();
        stand_ins.people.clone_from(&self.people);
        stand_ins.accounts.clone_from(&self.accounts);
        drop(stand_ins);
        Ok(app)
    }
}

impl TestApp {
    /// A second session, to use on another thread while this one is busy.
    pub fn session(&self) -> Session {
        let state = self.state.borrow();
        let stand_ins = self.stand_ins.borrow();
        Session {
            address: self.database.address(),
            plugin: self.plugin.clone(),
            actor: state.actor.clone(),
            settings: state.settings.clone(),
            cloud_address: state.cloud_address.clone(),
            sharing: stand_ins.sharing.clone(),
            people: stand_ins.people.clone(),
            accounts: stand_ins.accounts.clone(),
        }
    }
}
