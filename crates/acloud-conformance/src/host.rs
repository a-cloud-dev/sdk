use std::collections::{BTreeMap, VecDeque};

#[allow(unsafe_code)]
pub mod bindings {
    wasmtime::component::bindgen!({
        path: ["../../wit/platform", "../../wit/http", "../acloud/wit"],
        world: "acloud:sdk/plugin@0.1.0",
    });
}

use bindings::acloud::platform::{authorization, config, identity, log, sql};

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
    /// Answers statements instead of `answers`, without recording them.
    pub database: Option<Box<dyn Database>>,
}

impl Journal {
    fn command(&mut self, command: &str) -> Result<(), sql::Error> {
        match &mut self.database {
            Some(database) => database.command(command).map_err(sql::Error::Invalid),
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
    ) -> Result<sql::Rows, sql::Error> {
        if let Some(database) = &mut self.database {
            let found = database.query(&statement, &parameters);
            let rows = found.map_err(sql::Error::Invalid)?;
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
    ) -> Result<u64, sql::Error> {
        self.query(statement, parameters).map(|rows| rows.affected)
    }

    fn begin(&mut self) -> Result<(), sql::Error> {
        self.command("begin")
    }

    fn commit(&mut self) -> Result<(), sql::Error> {
        self.command("commit")
    }

    fn rollback(&mut self) -> Result<(), sql::Error> {
        self.command("rollback")
    }
}

impl identity::Host for Journal {
    fn current(&mut self) -> Result<identity::Actor, identity::Error> {
        Ok(identity::Actor {
            id: "7".to_owned(),
            display_name: "Ada".to_owned(),
            language: None,
            time_zone: None,
            kind: identity::ActorKind::User,
        })
    }

    fn lookup(&mut self, _: Vec<String>) -> Result<Vec<identity::Person>, identity::Error> {
        Ok(Vec::new())
    }
}

impl config::Host for Journal {
    fn get(&mut self, name: String) -> Result<Option<config::Value>, config::Error> {
        Ok(self.settings.get(&name).cloned().map(config::Value::Text))
    }
}

impl log::Host for Journal {
    fn write(
        &mut self,
        _: log::Level,
        message: String,
        fields: Vec<(String, String)>,
    ) -> Result<(), log::Error> {
        let fields: Vec<String> = fields.into_iter().map(|(_, value)| value).collect();
        self.events
            .push(format!("log: {message} {}", fields.join(" ")));
        Ok(())
    }
}

impl authorization::Host for Journal {
    fn register(&mut self, kind: String, id: String) -> Result<(), authorization::Error> {
        self.events.push(format!("register {kind} {id}"));
        Ok(())
    }

    fn transfer(&mut self, _: String, _: String, _: String) -> Result<(), authorization::Error> {
        Ok(())
    }

    fn unregister(&mut self, _: String, _: String) -> Result<(), authorization::Error> {
        Ok(())
    }

    fn check(
        &mut self,
        _: authorization::ResourceRef,
        _: String,
    ) -> Result<bool, authorization::Error> {
        Ok(false)
    }

    fn grant(
        &mut self,
        _: String,
        _: String,
        recipient: authorization::Grantee,
        actions: Vec<String>,
    ) -> Result<authorization::ShareEntry, authorization::Error> {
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
    ) -> Result<Vec<authorization::ShareEntry>, authorization::Error> {
        Ok(Vec::new())
    }

    fn revoke(&mut self, _: i64) -> Result<(), authorization::Error> {
        Ok(())
    }
}
