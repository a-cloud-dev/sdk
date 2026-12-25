//! Runs one task per connection on the one thread of the running part.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll, Wake, Waker};

use super::connection::Connection;
use super::step::log_later;
use super::workers::{self, Worker};
use super::{PartEvent, hall};
use crate::{Error, Result, host, log};

pub type Task = Pin<Box<dyn Future<Output = Result<()>>>>;
/// Finds the function of a port by the name of the port.
pub type Open = fn(&str, Connection) -> Option<Task>;

/// While this lives, the code of a connection runs and not a step.
struct InPart(Option<log::Write>);

impl InPart {
    fn enter() -> Self {
        Self(log::redirect(Some(log_later)))
    }
}

impl Drop for InPart {
    fn drop(&mut self) {
        log::redirect(self.0);
    }
}

#[derive(Default)]
struct Ready(Mutex<BTreeSet<u64>>);

impl Ready {
    fn add(&self, connection: u64) {
        let mut waiting = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        waiting.insert(connection);
    }

    fn next(&self) -> Option<u64> {
        let mut waiting = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        waiting.pop_first()
    }
}

struct Wakes {
    connection: u64,
    ready: Arc<Ready>,
}

impl Wake for Wakes {
    fn wake(self: Arc<Self>) {
        self.ready.add(self.connection);
    }
}

pub(crate) struct Runner {
    open: Open,
    tasks: BTreeMap<u64, Task>,
    ready: Arc<Ready>,
}

impl Runner {
    pub(crate) fn new(open: Open, workers: &'static [Worker]) -> Self {
        let ready = Arc::<Ready>::default();
        // The server counts connections up from 1.
        let numbers = (0..=u64::MAX).rev();
        let tasks: BTreeMap<u64, Task> = numbers.zip(workers::tasks(workers)).collect();
        tasks.keys().for_each(|number| ready.add(*number));
        Self { open, tasks, ready }
    }

    /// Takes in what happened and lets every connection go on that can. Returns
    /// how many milliseconds the next one waits for at most.
    pub(crate) fn turn(&mut self, events: Vec<PartEvent>) -> Option<u32> {
        let _inside = InPart::enter();
        for event in events {
            match event {
                PartEvent::Arrived {
                    connection,
                    port,
                    peer,
                } => self.begin(connection, &port, peer),
                event => hall::take(event),
            }
        }
        let next = hall::ring();
        while let Some(connection) = self.ready.next() {
            self.go_on(connection);
        }
        if next == Some(0) { hall::ring() } else { next }
    }

    fn begin(&mut self, number: u64, port: &str, peer: String) {
        hall::enter(number);
        if let Some(task) = (self.open)(port, Connection::new(number, peer)) {
            self.tasks.insert(number, task);
            self.ready.add(number);
        } else {
            hall::leave(number);
        }
    }

    fn go_on(&mut self, connection: u64) {
        let Some(task) = self.tasks.get_mut(&connection) else {
            return;
        };
        let waker = Waker::from(Arc::new(Wakes {
            connection,
            ready: self.ready.clone(),
        }));
        let ended = task.as_mut().poll(&mut Context::from_waker(&waker));
        let Poll::Ready(outcome) = ended else {
            return;
        };
        let has_left = hall::with(connection, |line| line.has_ended);
        self.tasks.remove(&connection);
        hall::leave(connection);
        if let Err(error) = outcome
            && !has_left
        {
            note("a connection failed", "", &error);
        }
    }
}

pub(super) fn note(what: &str, name: &str, error: &Error) {
    let detail = error.detail().unwrap_or(error.message());
    let fields = [("detail", detail), ("name", name)];
    let count = if name.is_empty() { 1 } else { 2 };
    log::write(log::Level::Error, what, &fields[..count]);
}

/// Keeps running until the server ends the part.
#[doc(hidden)]
pub fn run(open: Open, workers: &'static [Worker]) {
    let mut runner = Runner::new(open, workers);
    let mut longest = runner.turn(Vec::new());
    loop {
        longest = runner.turn(host::part_wait(longest));
    }
}
