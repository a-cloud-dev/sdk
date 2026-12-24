use super::bindings::acloud::service::connections::{self, Event};
use super::bindings::wasi::clocks::monotonic_clock;
use crate::service::PartEvent;

fn event(found: Event) -> PartEvent {
    match found {
        Event::Arrived(new) => PartEvent::Arrived {
            connection: new.connection,
            port: new.port,
            peer: new.peer,
        },
        Event::Received(chunk) => PartEvent::Received {
            connection: chunk.connection,
            bytes: chunk.bytes,
        },
        Event::Sent(connection) => PartEvent::Sent(connection),
        Event::Secured(connection) => PartEvent::Secured(connection),
        Event::Closed(ending) => PartEvent::Closed(ending.connection),
        Event::Told(news) => PartEvent::Told {
            connection: news.connection,
            text: news.text,
        },
        Event::Missed(connection) => PartEvent::Missed(connection),
        Event::Answered(outcome) => PartEvent::Answered {
            step: outcome.step,
            answer: outcome.answer,
        },
        Event::SignedIn(entry) => PartEvent::SignedIn {
            connection: entry.connection,
            person: entry.person,
        },
        Event::Stopping(connection) => PartEvent::Stopping(connection),
    }
}

pub(crate) fn part_wait(milliseconds: Option<u32>) -> Vec<PartEvent> {
    let found = connections::wait(milliseconds);
    found.into_iter().map(event).collect()
}

pub(crate) fn part_receive(connection: u64) {
    connections::receive(connection);
}

pub(crate) fn part_send(connection: u64, bytes: &[u8]) {
    connections::send(connection, bytes);
}

pub(crate) fn part_secure(connection: u64, last: &[u8]) {
    connections::secure(connection, last);
}

pub(crate) fn part_close(connection: u64) {
    connections::close(connection);
}

pub(crate) fn part_listen(connection: u64, name: &str) -> bool {
    connections::listen(connection, name)
}

pub(crate) fn part_identified(connection: u64) {
    connections::identified(connection);
}

pub(crate) fn part_sign_in(connection: u64, name: &str, password: &str) {
    connections::sign_in(connection, name, password);
}

pub(crate) fn part_step(name: &str, input: &[u8], by: Option<u64>) -> u64 {
    connections::step(name, input, by)
}

/// Milliseconds that only go forward.
pub(crate) fn part_clock() -> u64 {
    monotonic_clock::now() / 1_000_000
}
