//! The server's side of the connections of a running part, without a network.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::host::Connections;
use crate::service::dns::LookupKind;
use crate::service::{Failure, PartEvent, SignIn, Trust};
use crate::testing::declared::Declared;

use super::Local;
use super::outward::Certificate;
use super::signing_in::{self, Talk};

const NAMES: usize = 100;
const NAME_BYTES: usize = 200;

/// Every connection of a test program has a number of its own.
static LAST: AtomicU64 = AtomicU64::new(0);

pub(super) fn next_number() -> u64 {
    LAST.fetch_add(1, Ordering::Relaxed) + 1
}

#[derive(Default)]
struct Wire {
    typed: Vec<u8>,
    answered: Vec<u8>,
    is_asked: bool,
    is_secure: bool,
    person: Option<Person>,
    names: BTreeSet<String>,
    /// What the other side is known by, if the plugin connected to it.
    certificate: Option<Certificate>,
    talk: Talk,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::testing) struct Person {
    pub(in crate::testing) id: String,
    pub(in crate::testing) name: String,
}

/// A step the running part asked for.
pub(in crate::testing) struct Asked {
    pub(in crate::testing) step: u64,
    pub(in crate::testing) name: String,
    pub(in crate::testing) input: Vec<u8>,
    pub(in crate::testing) by: Option<Person>,
}

#[derive(Default)]
pub(in crate::testing) struct Network {
    wires: BTreeMap<u64, Wire>,
    events: Vec<PartEvent>,
    asked: VecDeque<Asked>,
    passwords: Vec<(Person, String)>,
    /// What ended connections were still sent.
    left_behind: BTreeMap<u64, Vec<u8>>,
    clock: u64,
}

impl Network {
    pub(in crate::testing) fn let_in(&mut self, id: &str, name: &str, password: &str) {
        let person = Person {
            id: id.to_owned(),
            name: name.to_owned(),
        };
        self.passwords.push((person, password.to_owned()));
    }

    pub(in crate::testing) fn arrive(&mut self, port: &str, is_secure: bool) -> u64 {
        let connection = next_number();
        self.lay(connection, is_secure, None);
        self.events.push(PartEvent::Arrived {
            connection,
            port: port.to_owned(),
            peer: "192.0.2.1".to_owned(),
        });
        connection
    }

    pub(super) fn lay(
        &mut self,
        connection: u64,
        is_secure: bool,
        certificate: Option<Certificate>,
    ) {
        let wire = Wire {
            is_secure,
            certificate,
            ..Wire::default()
        };
        self.wires.insert(connection, wire);
    }

    pub(super) fn push(&mut self, event: PartEvent) {
        self.events.push(event);
    }

    pub(in crate::testing) fn is_secure(&self, connection: u64) -> bool {
        let wire = self.wires.get(&connection);
        wire.is_some_and(|wire| wire.is_secure)
    }

    pub(in crate::testing) fn hand_over(&mut self, connection: u64, bytes: &[u8]) -> bool {
        let Some(wire) = self.wires.get_mut(&connection) else {
            return false;
        };
        wire.typed.extend_from_slice(bytes);
        self.pass_on(connection);
        true
    }

    fn pass_on(&mut self, connection: u64) {
        if let Some(wire) = self.wires.get_mut(&connection)
            && wire.is_asked
            && !wire.typed.is_empty()
        {
            wire.is_asked = false;
            let bytes = std::mem::take(&mut wire.typed);
            if wire.talk.repeats_the_key(&bytes) {
                return self.end(connection, true);
            }
            wire.talk.heard(&bytes);
            self.events.push(PartEvent::Received { connection, bytes });
        }
    }

    pub(in crate::testing) fn is_open(&self, connection: u64) -> bool {
        self.wires.contains_key(&connection)
    }

    pub(in crate::testing) fn leave(&mut self, connection: u64) {
        self.end(connection, false);
    }

    fn end(&mut self, connection: u64, has_repeated_key: bool) {
        if let Some(wire) = self.wires.remove(&connection) {
            self.left_behind.insert(connection, wire.answered);
            self.events.push(PartEvent::Closed {
                connection,
                has_repeated_key,
            });
        }
    }

    /// What the part sent and nobody read yet, also after the connection ended.
    pub(in crate::testing) fn sent_to(&mut self, connection: u64) -> &mut Vec<u8> {
        match self.wires.get_mut(&connection) {
            Some(wire) => &mut wire.answered,
            None => self.left_behind.entry(connection).or_default(),
        }
    }

    pub(in crate::testing) fn stop(&mut self, connection: u64) {
        self.events.push(PartEvent::Stopping(connection));
    }

    /// Connections the plugin opened itself hear nothing, as on a real server, so
    /// it can finish what it sends.
    pub(in crate::testing) fn stop_all(&mut self) {
        let mine = self
            .wires
            .iter()
            .filter(|(_, wire)| wire.certificate.is_none());
        let stopping = mine.map(|(line, _)| PartEvent::Stopping(*line));
        self.events.extend(stopping);
    }

    /// Tells the connections that listen to this name.
    pub(in crate::testing) fn tell(&mut self, name: &str, text: &str) {
        let listening = self
            .wires
            .iter()
            .filter(|(_, wire)| wire.names.contains(name));
        self.events
            .extend(listening.map(|(connection, _)| PartEvent::Told {
                connection: *connection,
                text: text.to_owned(),
            }));
    }

    pub(in crate::testing) fn miss(&mut self) {
        let listening = self.wires.iter().filter(|(_, wire)| !wire.names.is_empty());
        let missed = listening.map(|(connection, _)| PartEvent::Missed(*connection));
        self.events.extend(missed);
    }

    pub(in crate::testing) fn take_events(&mut self) -> Vec<PartEvent> {
        std::mem::take(&mut self.events)
    }

    pub(in crate::testing) fn has_events(&self) -> bool {
        !self.events.is_empty()
    }

    pub(in crate::testing) fn take_asked(&mut self) -> Option<Asked> {
        self.asked.pop_front()
    }

    pub(in crate::testing) fn answer(&mut self, step: u64, answer: Result<Vec<u8>, String>) {
        self.events.push(PartEvent::Answered { step, answer });
    }

    pub(in crate::testing) fn pass(&mut self, milliseconds: u64) {
        self.clock = self.clock.saturating_add(milliseconds);
    }

    fn recognised(&self, connection: u64, name: &str, password: &str) -> Option<Person> {
        let wire = self.wires.get(&connection)?;
        if !wire.is_secure || wire.certificate.is_some() || wire.person.is_some() {
            return None;
        }
        let mut known = self.passwords.iter();
        let found = known.find(|(person, right)| person.name == name && right == password);
        found.map(|(person, _)| person.clone())
    }
}

impl Connections for Local {
    fn receive(&mut self, connection: u64) {
        let network = &mut self.0.borrow_mut().network;
        if let Some(wire) = network.wires.get_mut(&connection) {
            wire.is_asked = true;
        }
        network.pass_on(connection);
    }

    fn send(&mut self, connection: u64, bytes: &[u8]) {
        let network = &mut self.0.borrow_mut().network;
        if let Some(wire) = network.wires.get_mut(&connection) {
            wire.talk.said(bytes);
            wire.answered.extend_from_slice(bytes);
            network.events.push(PartEvent::Sent(connection));
        }
    }

    fn secure(&mut self, connection: u64, last: &[u8]) {
        let mut held = self.0.borrow_mut();
        let network = &mut held.network;
        let Some(wire) = network.wires.get_mut(&connection) else {
            return;
        };
        if wire.is_secure || wire.certificate.is_some() {
            network.leave(connection);
            return;
        }
        wire.answered.extend_from_slice(last);
        wire.typed.clear();
        wire.is_asked = false;
        wire.is_secure = true;
        network.events.push(PartEvent::Secured(connection));
    }

    fn close(&mut self, connection: u64) {
        self.0.borrow_mut().network.leave(connection);
    }

    fn listen(&mut self, connection: u64, name: &str) -> bool {
        let network = &mut self.0.borrow_mut().network;
        let Some(wire) = network.wires.get_mut(&connection) else {
            return false;
        };
        let is_known = wire.names.contains(name);
        if name.len() > NAME_BYTES || (!is_known && wire.names.len() >= NAMES) {
            return false;
        }
        wire.names.insert(name.to_owned());
        true
    }

    fn identified(&mut self, _connection: u64) {}

    fn attend(&mut self) -> u64 {
        let network = &mut self.0.borrow_mut().network;
        let number = next_number();
        network.lay(number, false, None);
        number
    }

    fn sign_in(&mut self, connection: u64, name: &str, password: &str) {
        let network = &mut self.0.borrow_mut().network;
        let found = network.recognised(connection, name, password);
        let person = found.as_ref().map(|person| person.id.clone());
        if let Some(wire) = network.wires.get_mut(&connection)
            && found.is_some()
        {
            wire.person = found;
        }
        network
            .events
            .push(PartEvent::SignedIn { connection, person });
    }

    fn step(&mut self, name: &str, input: &[u8], by: Option<u64>) -> u64 {
        let network = &mut self.0.borrow_mut().network;
        let step = next_number();
        let person = by.map(|by| {
            let wire = network.wires.get(&by);
            wire.and_then(|wire| wire.person.clone())
        });
        match person {
            Some(None) => {
                let nobody = "nobody is signed in on this connection";
                network.answer(step, Err(nobody.to_owned()));
            }
            person => network.asked.push_back(Asked {
                step,
                name: name.to_owned(),
                input: input.to_vec(),
                by: person.flatten(),
            }),
        }
        step
    }

    fn connect(&mut self, reach: &str, server: &str, port: u16, trust: Option<Trust>) -> u64 {
        let mut held = self.0.borrow_mut();
        let is_allowed = held
            .declared
            .as_ref()
            .is_none_or(|declared| declared.connects(reach, server, port));
        let entered = if is_allowed {
            held.names.enter(server, port, trust)
        } else {
            Err(Failure::Denied)
        };
        let connection = held.network.answer_connect(entered, trust.is_some());
        if let Some(wire) = held.network.wires.get_mut(&connection) {
            let host = server.trim_end_matches('.').to_ascii_lowercase();
            wire.talk.address = signing_in::address((reach.to_owned(), host, port));
            wire.talk.is_verified = trust == Some(Trust::Verified);
        }
        connection
    }

    fn encrypt(&mut self, connection: u64, trust: Trust) {
        let mut held = self.0.borrow_mut();
        let network = &mut held.network;
        let Some(wire) = network.wires.get_mut(&connection) else {
            return;
        };
        let is_taken = wire.certificate.is_some_and(|known| known.is_taken(trust));
        if wire.is_secure || !is_taken {
            network.leave(connection);
            return;
        }
        wire.typed.clear();
        wire.is_asked = false;
        wire.is_secure = true;
        wire.talk.encrypted(trust == Trust::Verified);
        network.events.push(PartEvent::Secured(connection));
    }

    fn send_secret(&mut self, connection: u64, name: &str, form: SignIn<'_>) -> u64 {
        let mut held = self.0.borrow_mut();
        let step = next_number();
        let ended = Err("the connection has ended".to_owned());
        let answer = match held.network.wires.remove(&connection) {
            None => ended,
            Some(mut wire) => {
                let line = held.signed_in(&mut wire.talk, name, form);
                if let Ok(line) = &line {
                    wire.answered.extend_from_slice(line.as_bytes());
                }
                held.network.wires.insert(connection, wire);
                line.map(|_| Vec::new()).map_err(str::to_owned)
            }
        };
        held.network.answer(step, answer);
        step
    }

    fn look_up(&mut self, kind: LookupKind, name: &str) -> u64 {
        let mut held = self.0.borrow_mut();
        let is_allowed = held.declared.as_ref().is_none_or(Declared::looks_up);
        let answer = if is_allowed {
            held.names.look_up(kind, name)
        } else {
            Err(Failure::Denied)
        };
        let lookup = next_number();
        held.network.push(PartEvent::Found { lookup, answer });
        lookup
    }

    fn clock(&mut self) -> u64 {
        self.0.borrow().network.clock
    }
}
