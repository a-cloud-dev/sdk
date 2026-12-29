//! What the running part remembers of its connections and steps between events.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::task::{Poll, Waker};

use super::PartEvent;
use super::dns::Finding;
use super::outward::Failure;
use crate::host;

#[derive(Default)]
pub(super) struct Line {
    pub(super) buffer: Vec<u8>,
    pub(super) is_asked: bool,
    pub(super) has_ended: bool,
    pub(super) has_repeated_key: bool,
    /// The server ends soon: what was begun is finished, nothing new begins.
    pub(super) is_leaving: bool,
    pub(super) is_sent: bool,
    pub(super) is_secured: bool,
    pub(super) has_missed: bool,
    pub(super) is_skipping: bool,
    pub(super) news: VecDeque<String>,
    pub(super) entry: Option<Option<String>>,
    pub(super) opening: Option<Result<String, Failure>>,
    waker: Option<Waker>,
}

/// Something asked of the server that is answered once.
struct Waited<T> {
    answer: Option<T>,
    waker: Option<Waker>,
}

impl<T> Default for Waited<T> {
    fn default() -> Self {
        Self {
            answer: None,
            waker: None,
        }
    }
}

impl<T> Waited<T> {
    fn poll(&mut self, waker: &Waker) -> Poll<T> {
        if let Some(answer) = self.answer.take() {
            return Poll::Ready(answer);
        }
        self.waker = Some(waker.clone());
        Poll::Pending
    }

    fn answer(&mut self, answer: T) -> Option<Waker> {
        self.answer = Some(answer);
        self.waker.take()
    }
}

type StepAnswer = Result<Vec<u8>, String>;
type LookupAnswer = Result<Option<Finding>, Failure>;

#[derive(Default)]
struct Hall {
    lines: BTreeMap<u64, Line>,
    steps: BTreeMap<u64, Waited<StepAnswer>>,
    lookups: BTreeMap<u64, Waited<LookupAnswer>>,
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

/// Whether whatever belongs to this line has to end.
pub(super) fn is_over(connection: u64) -> bool {
    with(connection, |line| line.has_ended || line.is_leaving)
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

pub(super) fn poll_step(step: u64, waker: &Waker) -> Poll<StepAnswer> {
    HALL.with_borrow_mut(|hall| match hall.steps.get_mut(&step) {
        Some(waited) => waited.poll(waker),
        None => Poll::Ready(Err("this step was never begun".to_owned())),
    })
}

pub(super) fn begin_lookup(lookup: u64) {
    HALL.with_borrow_mut(|hall| hall.lookups.insert(lookup, Waited::default()));
}

pub(super) fn forget_lookup(lookup: u64) {
    HALL.with_borrow_mut(|hall| hall.lookups.remove(&lookup));
}

pub(super) fn poll_lookup(lookup: u64, waker: &Waker) -> Poll<LookupAnswer> {
    HALL.with_borrow_mut(|hall| match hall.lookups.get_mut(&lookup) {
        Some(waited) => waited.poll(waker),
        None => Poll::Ready(Err(Failure::Invalid)),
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
        PartEvent::Closed {
            connection,
            has_repeated_key,
        } => at(connection, |line| {
            line.has_ended = true;
            line.has_repeated_key = has_repeated_key;
        }),
        PartEvent::Told { connection, text } => at(connection, |line| line.news.push_back(text)),
        PartEvent::Missed(connection) => at(connection, |line| line.has_missed = true),
        PartEvent::SignedIn { connection, person } => {
            at(connection, |line| line.entry = Some(person));
        }
        PartEvent::Answered { step, answer } => {
            let waker = HALL.with_borrow_mut(|hall| {
                let waited = hall.steps.get_mut(&step)?;
                waited.answer(answer)
            });
            wake(waker);
        }
        PartEvent::Found { lookup, answer } => {
            let waker = HALL.with_borrow_mut(|hall| {
                let waited = hall.lookups.get_mut(&lookup)?;
                waited.answer(answer)
            });
            wake(waker);
        }
        PartEvent::Opened { connection, peer } => {
            at(connection, |line| line.opening = Some(peer));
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
