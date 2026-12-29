//! Clients that connect to the ports of the plugin, without a network.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use super::TestApp;
use super::calls::Calls;
use super::host::{PostgresHost, State};
use super::stand_ins::{Asked, Certificate, Local, Shared};
use crate::__private::ServiceHandler;
use crate::host::{Installed, install};
use crate::service::Runner;
use crate::{Actor, Error, Result};

const ALWAYS: &str = "always";

fn handler() -> Result<&'static ServiceHandler> {
    let handler = inventory::iter::<ServiceHandler>.into_iter().next();
    handler.ok_or_else(|| Error::internal("no module is marked #[acloud::service]"))
}

/// The running part of a `TestApp` and what it reaches.
#[derive(Clone)]
pub(super) struct RunningPart {
    state: Rc<RefCell<State>>,
    stand_ins: Shared,
    runner: Rc<RefCell<Option<Runner>>>,
}

impl RunningPart {
    pub(super) fn new(state: Rc<RefCell<State>>, stand_ins: Shared) -> Self {
        Self {
            state,
            stand_ins,
            runner: Rc::default(),
        }
    }

    fn installed(&self) -> Installed {
        self.state.borrow_mut().calls = Calls::default();
        self.stand_ins.borrow_mut().begin_call();
        install(Box::new(PostgresHost {
            state: self.state.clone(),
            services: Local(self.stand_ins.clone()),
        }))
    }

    /// Lets the part hear what requests and jobs have told since it last worked.
    fn hear(&self) -> Result<()> {
        if self.stand_ins.borrow().network.has_events() {
            self.work()?;
        }
        Ok(())
    }

    /// Lets the part and its steps work until nothing is left to do.
    fn work(&self) -> Result<()> {
        let handler = handler()?;
        let mut runner = self.runner.borrow_mut();
        let runner = runner.get_or_insert_with(|| Runner::new(handler.open, handler.workers));
        loop {
            let events = self.stand_ins.borrow_mut().network.take_events();
            let is_idle = events.is_empty();
            let soon = {
                let _installed = self.installed();
                self.state.borrow_mut().is_in_part = true;
                let soon = runner.turn(events);
                self.state.borrow_mut().is_in_part = false;
                soon == Some(0)
            };
            let mut has_run = false;
            loop {
                let asked = self.stand_ins.borrow_mut().network.take_asked();
                let Some(asked) = asked else { break };
                self.step(handler, asked);
                has_run = true;
            }
            let has_news = self.stand_ins.borrow().network.has_events();
            if is_idle && !soon && !has_run && !has_news {
                return Ok(());
            }
        }
    }

    fn step(&self, handler: &ServiceHandler, asked: Asked) {
        let _installed = self.installed();
        let has_person = asked.by.is_some();
        let actor = match asked.by {
            Some(person) => Actor {
                id: person.id,
                account: None,
                name: person.name,
                language: None,
                time_zone: None,
                is_service: false,
                is_anonymous: false,
            },
            None => {
                let plugin = self.stand_ins.borrow().plugin.clone();
                Actor {
                    id: plugin.clone(),
                    account: None,
                    name: plugin,
                    language: None,
                    time_zone: None,
                    is_service: true,
                    is_anonymous: false,
                }
            }
        };
        let before = std::mem::replace(&mut self.state.borrow_mut().actor, actor);
        self.stand_ins.borrow_mut().background = !has_person;
        let ran = (handler.step)(&asked.name, &asked.input);
        let exceeded = self.state.borrow().calls.exceeded();
        let answer = exceeded.map_or(ran, |message| Err(message.to_owned()));
        self.state.borrow_mut().actor = before;
        self.stand_ins.borrow_mut().background = false;
        self.stand_ins
            .borrow_mut()
            .network
            .answer(asked.step, answer);
    }
}

/// Another server on the internet that the plugin can connect to.
pub struct Server {
    part: RunningPart,
    name: String,
    port: u16,
}

impl Server {
    /// The next connection the plugin opened to this server.
    pub fn visitor(&mut self) -> Result<Client> {
        self.part.work()?;
        let mut held = self.part.stand_ins.borrow_mut();
        let number = held.names.visitor(&self.name, self.port);
        drop(held);
        let number = number
            .ok_or_else(|| Error::internal(format_args!("nobody connected to {}", self.name)))?;
        Ok(Client {
            part: self.part.clone(),
            number,
        })
    }

    /// Nobody can connect to it any more. Open connections stay.
    pub fn shut(self) {
        let mut held = self.part.stand_ins.borrow_mut();
        held.names.shut(&self.name, self.port);
    }
}

/// The other side of a connection to a port of the plugin, or from it to a
/// [`Server`].
pub struct Client {
    part: RunningPart,
    number: u64,
}

impl TestApp {
    /// Lets this person sign in on connections with a password made for the app.
    pub fn app_password(&mut self, id: &str, name: &str, password: &str) {
        let mut held = self.stand_ins.borrow_mut();
        held.network.let_in(id, name, password);
    }

    /// Connects to a port of the plugin.
    pub fn connect(&mut self, port: u16) -> Result<Client> {
        let mut ports = handler()?.ports.iter();
        let found = ports.find(|(_, number, _)| *number == port);
        let (name, _, encryption) = found
            .ok_or_else(|| Error::internal(format_args!("no function has the port {port}")))?;
        let is_secure = *encryption == ALWAYS;
        let number = self.stand_ins.borrow_mut().network.arrive(name, is_secure);
        let client = Client {
            part: self.part.clone(),
            number,
        };
        client.part.work()?;
        Ok(client)
    }

    /// Another server on the internet, for `acloud::service::connect`.
    pub fn server(&mut self, name: &str, port: u16, certificate: Certificate) -> Server {
        let mut held = self.stand_ins.borrow_mut();
        held.names.open(name, port, certificate);
        drop(held);
        Server {
            part: self.part.clone(),
            name: name.to_owned(),
            port,
        }
    }

    /// Lets the connections hear that something may have been told in vain, as
    /// after a lost network between the servers.
    pub fn news_were_missed(&mut self) -> Result<()> {
        self.stand_ins.borrow_mut().network.miss();
        self.part.work()
    }

    /// Lets the workers start and go on until they wait.
    pub fn run_workers(&mut self) -> Result<()> {
        self.part.work()
    }

    /// Asks every connection and every worker to end, as before a stop or an update.
    pub fn server_stops(&mut self) -> Result<()> {
        self.stand_ins.borrow_mut().network.stop_all();
        self.part.work()
    }

    /// Lets time pass for everything the connections wait for.
    pub fn let_pass(&mut self, time: Duration) -> Result<()> {
        let milliseconds = u64::try_from(time.as_millis()).unwrap_or(u64::MAX);
        self.stand_ins.borrow_mut().network.pass(milliseconds);
        self.part.work()
    }
}

impl Client {
    /// Sends text or bytes and lets the plugin work until it waits again.
    pub fn send(&mut self, data: impl AsRef<[u8]>) -> Result<()> {
        let mut held = self.part.stand_ins.borrow_mut();
        let is_open = held.network.hand_over(self.number, data.as_ref());
        drop(held);
        if is_open {
            self.part.work()
        } else {
            Err(Error::internal("the plugin closed this connection"))
        }
    }

    /// The next line the plugin sent, without its end.
    pub fn line(&mut self) -> Result<String> {
        self.part.hear()?;
        let mut held = self.part.stand_ins.borrow_mut();
        let sent = held.network.sent_to(self.number);
        let end = sent.iter().position(|byte| *byte == b'\n');
        let end = end.ok_or_else(|| Error::internal("the plugin sent no further line"))?;
        let line: Vec<u8> = sent.drain(..=end).collect();
        let line = String::from_utf8_lossy(&line);
        Ok(line.trim_end_matches(['\r', '\n']).to_owned())
    }

    /// Everything the plugin sent that was not read yet.
    pub fn received(&mut self) -> Result<Vec<u8>> {
        self.part.hear()?;
        let mut held = self.part.stand_ins.borrow_mut();
        Ok(std::mem::take(held.network.sent_to(self.number)))
    }

    /// Whether the connection is encrypted.
    pub fn is_encrypted(&self) -> bool {
        self.part.stand_ins.borrow().network.is_secure(self.number)
    }

    /// Whether the plugin has ended the connection.
    pub fn is_closed(&self) -> bool {
        !self.part.stand_ins.borrow().network.is_open(self.number)
    }

    /// Tells the plugin that the server is about to stop.
    pub fn server_stops(&mut self) -> Result<()> {
        let mut held = self.part.stand_ins.borrow_mut();
        held.network.stop(self.number);
        drop(held);
        self.part.work()
    }

    /// Goes away, as a client that loses its network.
    pub fn leave(self) -> Result<()> {
        self.part.stand_ins.borrow_mut().network.leave(self.number);
        self.part.work()
    }
}
