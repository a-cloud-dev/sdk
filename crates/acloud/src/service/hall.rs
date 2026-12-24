//! What the running part remembers of its connections and steps between events.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::task::{Poll, Waker};

use super::PartEvent;
use crate::host;

#[derive(Default)]
pub(super) struct Line {
    pub(super) buffer: Vec<u8>,
    pub(super) is_asked: bool,
    pub(super) has_ended: bool,
    /// The server ends soon: what was begun is finished, nothing new begins.
    pub(super) is_leaving: bool,
    pub(super) is_sent: bool,
    pub(super) is_secured: bool,
    pub(super) has_missed: bool,
    pub(super) is_skipping: bool,
    pub(super) news: VecDeque<String>,
    pub(super) entry: Option<Option<String>>,
    waker: Option<Waker>,
}

#[derive(Default)]
struct Waited {
    answer: Option<Result<Vec<u8>, String>>,
    waker: Option<Waker>,
}

#[derive(Default)]
struct Hall {
    lines: BTreeMap<u64, Line>,
    steps: BTreeMap<u64, Waited>,
    timers: BTreeMap<(u64, u64), Waker>,
    last_timer: u64,
}

thread_local! {
    static HALL: RefCell<Hall> = RefCell::default();
}

fn wake(waker: Option<Waker>) {
    if let Some(waker) = waker {
        waker.wake();
    }
}

pub(super) fn enter(connection: u64) {
    HALL.with_borrow_mut(|hall| hall.lines.insert(connection, Line::default()));
}

pub(super) fn leave(connection: u64) {
    HALL.with_borrow_mut(|hall| hall.lines.remove(&connection));
}

/// Looks at a connection. One that is gone looks like one that has ended.
pub(super) fn with<T>(connection: u64, look: impl FnOnce(&mut Line) -> T) -> T {
    HALL.with_borrow_mut(|hall| match hall.lines.get_mut(&connection) {
        Some(line) => look(line),
        None => look(&mut Line {
            has_ended: true,
            ..Line::default()
        }),
    })
}

/// Looks at a connection and, while it is not ready, comes back at its next event.
pub(super) fn poll<T>(
    connection: u64,
    waker: &Waker,
    look: impl FnOnce(&mut Line) -> Poll<T>,
) -> Poll<T> {
    with(connection, |line| {
        let found = look(line);
        if found.is_pending() {
            line.waker = Some(waker.clone());
        }
        found
    })
}

pub(super) fn begin_step(step: u64) {
    HALL.with_borrow_mut(|hall| hall.steps.insert(step, Waited::default()));
}

pub(super) fn forget_step(step: u64) {
    HALL.with_borrow_mut(|hall| hall.steps.remove(&step));
}

pub(super) fn poll_step(step: u64, waker: &Waker) -> Poll<Result<Vec<u8>, String>> {
    HALL.with_borrow_mut(|hall| {
        let Some(waited) = hall.steps.get_mut(&step) else {
            return Poll::Ready(Err("this step was never begun".to_owned()));
        };
        match waited.answer.take() {
            Some(answer) => Poll::Ready(answer),
            None => {
                waited.waker = Some(waker.clone());
                Poll::Pending
            }
        }
    })
}

pub(super) fn set_timer(at: u64, waker: &Waker) -> (u64, u64) {
    HALL.with_borrow_mut(|hall| {
        hall.last_timer += 1;
        let key = (at, hall.last_timer);
        hall.timers.insert(key, waker.clone());
        key
    })
}

pub(super) fn drop_timer(key: (u64, u64)) {
    HALL.with_borrow_mut(|hall| hall.timers.remove(&key));
}

/// Wakes everyone whose time is up. Returns how long until the next one.
pub(super) fn ring() -> Option<u32> {
    let now = host::part_clock();
    let (due, next) = HALL.with_borrow_mut(|hall| {
        let later = hall.timers.split_off(&(now.saturating_add(1), 0));
        let due = std::mem::replace(&mut hall.timers, later);
        let next = hall.timers.keys().next().map(|(at, _)| at - now);
        (due, next)
    });
    let has_due = !due.is_empty();
    due.into_values().for_each(Waker::wake);
    if has_due {
        return Some(0);
    }
    next.map(|next| u32::try_from(next).unwrap_or(u32::MAX))
}

pub(super) fn take(event: PartEvent) {
    match event {
        PartEvent::Received { connection, bytes } => at(connection, |line| {
            line.is_asked = false;
            line.buffer.extend_from_slice(&bytes);
        }),
        PartEvent::Sent(connection) => at(connection, |line| line.is_sent = true),
        PartEvent::Secured(connection) => at(connection, |line| line.is_secured = true),
        PartEvent::Closed(connection) => at(connection, |line| line.has_ended = true),
        PartEvent::Told { connection, text } => at(connection, |line| line.news.push_back(text)),
        PartEvent::Missed(connection) => at(connection, |line| line.has_missed = true),
        PartEvent::SignedIn { connection, person } => {
            at(connection, |line| line.entry = Some(person));
        }
        PartEvent::Answered { step, answer } => {
            let waker = HALL.with_borrow_mut(|hall| {
                let waited = hall.steps.get_mut(&step)?;
                waited.answer = Some(answer);
                waited.waker.take()
            });
            wake(waker);
        }
        PartEvent::Stopping(connection) => at(connection, |line| line.is_leaving = true),
        PartEvent::Arrived { .. } => {}
    }
}

fn at(connection: u64, change: impl FnOnce(&mut Line)) {
    let waker = HALL.with_borrow_mut(|hall| {
        let line = hall.lines.get_mut(&connection)?;
        change(line);
        line.waker.take()
    });
    wake(waker);
}
