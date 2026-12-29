use super::bindings::acloud::service::connections::{self, Event};
use super::bindings::wasi::clocks::monotonic_clock;
use crate::service::dns::{Exchange, Finding, LookupKind, RawRecords, Tlsa};
use crate::service::{Failure, PartEvent, SignIn, Trust};

fn failure(found: connections::Failure) -> Failure {
    match found {
        connections::Failure::Denied => Failure::Denied,
        connections::Failure::Invalid => Failure::Invalid,
        connections::Failure::Missing => Failure::Missing,
        connections::Failure::Limit => Failure::Limit,
        connections::Failure::Unavailable(reason) => Failure::Unavailable(reason),
    }
}

fn finding(found: connections::Finding) -> Finding {
    let records = match found.records {
        connections::Records::Names(names) => RawRecords::Names(names),
        connections::Records::NoExchange => RawRecords::NoExchange,
        connections::Records::Exchanges(all) => {
            let all = all.into_iter().map(|one| Exchange {
                preference: one.preference,
                name: one.host,
            });
            RawRecords::Exchanges(all.collect())
        }
        connections::Records::Keys(all) => {
            let all = all.into_iter().map(|one| Tlsa {
                usage: one.usage,
                selector: one.selector,
                matching: one.matching,
                data: one.data,
            });
            RawRecords::Keys(all.collect())
        }
    };
    Finding {
        records,
        ttl: found.ttl,
        is_authentic: found.is_authentic,
    }
}

fn sent(trust: Trust) -> connections::Trust {
    match trust {
        Trust::Any => connections::Trust::Any,
        Trust::Verified => connections::Trust::Verified,
    }
}

/// The reason a.cloud gives for a connection it cut off itself.
const REPEATED_KEY: &str = "the other side repeated the key";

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
        Event::Closed(ending) => PartEvent::Closed {
            connection: ending.connection,
            has_repeated_key: ending.reason == REPEATED_KEY,
        },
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
        Event::Opened(opening) => PartEvent::Opened {
            connection: opening.connection,
            peer: opening.peer.map_err(failure),
        },
        Event::Found(findings) => PartEvent::Found {
            lookup: findings.lookup,
            answer: findings
                .answer
                .map(|found| found.map(finding))
                .map_err(failure),
        },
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

pub(crate) fn part_attend() -> u64 {
    connections::attend()
}

pub(crate) fn part_trouble(worker: &str, text: Option<&str>) {
    connections::trouble(worker, text);
}

pub(crate) fn part_sign_in(connection: u64, name: &str, password: &str) {
    connections::sign_in(connection, name, password);
}

pub(crate) fn part_step(name: &str, input: &[u8], by: Option<u64>) -> u64 {
    connections::step(name, input, by)
}

pub(crate) fn part_connect(reach: &str, server: &str, port: u16, trust: Option<Trust>) -> u64 {
    connections::connect(reach, server, port, trust.map(sent))
}

pub(crate) fn part_encrypt(connection: u64, trust: Trust) {
    connections::encrypt(connection, sent(trust));
}

pub(crate) fn part_send_secret(connection: u64, name: &str, form: SignIn<'_>) -> u64 {
    let form = match form {
        SignIn::Plain(user) => connections::SignInForm::Plain(user.to_owned()),
        SignIn::Login => connections::SignInForm::Login,
    };
    connections::send_secret(connection, name, &form)
}

pub(crate) fn part_look_up(kind: LookupKind, name: &str) -> u64 {
    let kind = match kind {
        LookupKind::Addresses => connections::LookupKind::Addresses,
        LookupKind::Mx => connections::LookupKind::Mx,
        LookupKind::Txt => connections::LookupKind::Txt,
        LookupKind::Ptr => connections::LookupKind::Ptr,
        LookupKind::Tlsa => connections::LookupKind::Tlsa,
    };
    connections::look_up(kind, name)
}

/// Milliseconds that only go forward.
pub(crate) fn part_clock() -> u64 {
    monotonic_clock::now() / 1_000_000
}
