use std::collections::{BTreeMap, VecDeque};

#[allow(unsafe_code)]
pub mod bindings {
    wasmtime::component::bindgen!({
        path: ["../../wit/platform", "../../wit/http", "../../wit/page", "../../wit/service", "../acloud/wit"],
        world: "acloud:sdk/full@0.1.0",
    });
}

use bindings::acloud::platform::{
    authorization, config, identity, log, peers, sql, transactions, types,
};
use bindings::wasi::clocks::wall_clock;
use bindings::wasi::random::random;

/// What the stand-in clock shows: 2026-12-22T09:30:00.000001Z.
const NOW_SECONDS: u64 = 1_797_931_800;

const HELD_PAGE: usize = 2;

/// A real database behind the stand-in, for measuring time.
pub trait Database: Send {
    fn query(
        &mut self,
        statement: &str,
        parameters: &[sql::Value],
    ) -> Result<Vec<Vec<sql::Value>>, String>;

    fn command(&mut self, command: &str) -> Result<(), String>;
}

/// What a plugin asked for, in order, and the rows it gets back.
#[derive(Default)]
pub struct Journal {
    pub events: Vec<String>,
    pub parameters: Vec<Vec<sql::Value>>,
    pub answers: VecDeque<Vec<Vec<sql::Value>>>,
    pub settings: BTreeMap<String, String>,
    /// The ids `accessible` reports, at most two in one page.
    pub held: Vec<String>,
    randoms: u64,
    /// Answers statements instead of `answers`, without recording them.
    pub database: Option<Box<dyn Database>>,
}

impl Journal {
    fn command(&mut self, command: &str) -> Result<(), types::Error> {
        match &mut self.database {
            Some(database) => database.command(command).map_err(types::Error::Invalid),
            None => {
                self.events.push(command.to_owned());
                Ok(())
            }
        }
    }
}

impl sql::Host for Journal {
    fn query(
        &mut self,
        statement: String,
        parameters: Vec<sql::Value>,
    ) -> Result<sql::Rows, types::Error> {
        if let Some(database) = &mut self.database {
            let found = database.query(&statement, &parameters);
            let rows = found.map_err(types::Error::Invalid)?;
            return Ok(sql::Rows {
                columns: Vec::new(),
                affected: rows.len() as u64,
                rows,
            });
        }
        self.events.push(statement);
        self.parameters.push(parameters);
        let rows = self.answers.pop_front().unwrap_or_default();
        Ok(sql::Rows {
            columns: Vec::new(),
            affected: rows.len() as u64,
            rows,
        })
    }

    fn execute(
        &mut self,
        statement: String,
        parameters: Vec<sql::Value>,
    ) -> Result<u64, types::Error> {
        self.query(statement, parameters).map(|rows| rows.affected)
    }
}

impl transactions::Host for Journal {
    fn begin(&mut self) -> Result<(), types::Error> {
        self.command("begin")
    }

    fn commit(&mut self) -> Result<(), types::Error> {
        self.command("commit")
    }

    fn rollback(&mut self) -> Result<(), types::Error> {
        self.command("rollback")
    }

    fn savepoint(&mut self) -> Result<(), types::Error> {
        self.command("savepoint")
    }

    fn release_savepoint(&mut self) -> Result<(), types::Error> {
        self.command("release")
    }

    fn rollback_to_savepoint(&mut self) -> Result<(), types::Error> {
        self.command("undo")
    }
}

impl identity::Host for Journal {
    fn current(&mut self) -> Result<identity::Actor, types::Error> {
        Ok(identity::Actor {
            id: "7".to_owned(),
            account: Some("ada".to_owned()),
            display_name: "Ada".to_owned(),
            language: None,
            time_zone: None,
            kind: identity::ActorKind::User,
        })
    }

    fn lookup(&mut self, _: Vec<String>) -> Result<Vec<identity::Person>, types::Error> {
        Ok(Vec::new())
    }

    fn standing_of(&mut self, ids: Vec<String>) -> Result<Vec<identity::Standing>, types::Error> {
        let gone = |_| identity::Standing::Gone;
        Ok(ids.into_iter().map(gone).collect())
    }

    fn caller(&mut self) -> Result<Option<String>, types::Error> {
        Ok(None)
    }
}

impl config::Host for Journal {
    fn get(&mut self, name: String) -> Result<Option<config::Value>, types::Error> {
        Ok(self.settings.get(&name).cloned().map(config::Value::Text))
    }

    fn address(&mut self) -> Result<String, types::Error> {
        Ok("https://cloud.test".to_owned())
    }
}

impl peers::Host for Journal {
    fn is_installed(&mut self, _: String) -> Result<bool, types::Error> {
        Ok(false)
    }
}

impl log::Host for Journal {
    fn write(
        &mut self,
        _: log::Level,
        message: String,
        fields: Vec<(String, String)>,
    ) -> Result<(), types::Error> {
        let fields: Vec<String> = fields.into_iter().map(|(_, value)| value).collect();
        self.events
            .push(format!("log: {message} {}", fields.join(" ")));
        Ok(())
    }
}

impl authorization::Host for Journal {
    fn my_actions(&mut self, _: authorization::ResourceRef) -> Result<Vec<String>, types::Error> {
        Ok(Vec::new())
    }

    fn register(&mut self, kind: String, id: String) -> Result<(), types::Error> {
        self.events.push(format!("register {kind} {id}"));
        Ok(())
    }

    fn transfer(&mut self, _: String, _: String, _: String) -> Result<(), types::Error> {
        Ok(())
    }

    fn unregister(&mut self, _: String, _: String) -> Result<(), types::Error> {
        Ok(())
    }

    fn check(&mut self, _: authorization::ResourceRef, _: String) -> Result<bool, types::Error> {
        Ok(false)
    }

    fn grant(
        &mut self,
        _: String,
        _: String,
        recipient: authorization::Grantee,
        actions: Vec<String>,
    ) -> Result<authorization::ShareEntry, types::Error> {
        Ok(authorization::ShareEntry {
            id: 1,
            grantee: recipient,
            actions,
        })
    }

    fn grants(
        &mut self,
        _: String,
        _: String,
    ) -> Result<Vec<authorization::ShareEntry>, types::Error> {
        Ok(Vec::new())
    }

    fn revoke(&mut self, _: i64) -> Result<(), types::Error> {
        Ok(())
    }

    fn register_shared(
        &mut self,
        kind: String,
        id: String,
        members: Vec<authorization::Member>,
    ) -> Result<(), types::Error> {
        let members = members.len();
        self.events
            .push(format!("register shared {kind} {id} with {members}"));
        Ok(())
    }

    fn accessible(
        &mut self,
        kind: String,
        action: String,
        after: Option<String>,
        _: u32,
    ) -> Result<authorization::ResourcePage, types::Error> {
        self.events.push(format!("accessible {kind} {action}"));
        let start = after.map_or(0, |after| {
            let found = self.held.iter().position(|id| *id == after);
            found.map_or(self.held.len(), |at| at + 1)
        });
        let found: Vec<&String> = self.held.iter().skip(start).take(HELD_PAGE).collect();
        let next = (start + found.len() < self.held.len())
            .then(|| found.last().map(|id| (*id).clone()))
            .flatten();
        let resources = found.into_iter().map(|id| authorization::HeldResource {
            id: id.clone(),
            actions: vec![action.clone()],
        });
        Ok(authorization::ResourcePage {
            resources: resources.collect(),
            next,
        })
    }

    fn allowed(
        &mut self,
        kind: String,
        id: String,
        action: String,
        people: Vec<String>,
    ) -> Result<Vec<String>, types::Error> {
        let count = people.len();
        self.events
            .push(format!("allowed {kind} {id} {action} of {count}"));
        Ok(people)
    }

    fn people(
        &mut self,
        kind: String,
        id: String,
        action: Option<String>,
        after: Option<String>,
        _: u32,
    ) -> Result<authorization::PeoplePage, types::Error> {
        let action = action.unwrap_or_default();
        self.events.push(format!("people {kind} {id} {action}"));
        let person = if after.is_none() { "1" } else { "2" };
        Ok(authorization::PeoplePage {
            people: vec![authorization::PersonActions {
                person: person.to_owned(),
                actions: vec![action],
            }],
            next: after.is_none().then(|| person.to_owned()),
        })
    }
}

impl wall_clock::Host for Journal {
    fn now(&mut self) -> wall_clock::Datetime {
        wall_clock::Datetime {
            seconds: NOW_SECONDS,
            nanoseconds: 1_000,
        }
    }
}

impl random::Host for Journal {
    fn get_random_u64(&mut self) -> u64 {
        self.randoms += 1;
        self.randoms
    }
}
