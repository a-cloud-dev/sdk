//! Work that runs later, outside of a request.
//!
//! A module marked [`jobs`](macro@crate::jobs) holds the functions, and gets a
//! constant for each to put work in the queue: `jobs::IMPORT.enqueue(&input)`.

use std::cell::Cell;
use std::marker::PhantomData;
use std::panic::Location;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::{Error, Result, Timestamp, db, error::at, host};

thread_local! {
    static ATTEMPT: Cell<u32> = const { Cell::new(0) };
}

/// A job that takes `T`.
pub struct Job<T> {
    name: &'static str,
    input: PhantomData<fn(T)>,
}

/// How and when one run is queued.
#[must_use = "nothing is queued until enqueue"]
pub struct Queued<T> {
    name: &'static str,
    run_at: Option<Timestamp>,
    key: Option<String>,
    input: PhantomData<fn(T)>,
}

impl<T: Serialize> Job<T> {
    #[doc(hidden)]
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            input: PhantomData,
        }
    }

    fn queued(&self) -> Queued<T> {
        Queued {
            name: self.name,
            run_at: None,
            key: None,
            input: PhantomData,
        }
    }

    /// Not before this time.
    pub fn at(&self, time: Timestamp) -> Queued<T> {
        self.queued().at(time)
    }

    /// One waiting run per key: a second one replaces the first.
    pub fn key(&self, key: impl Into<String>) -> Queued<T> {
        self.queued().key(key)
    }

    /// Queues a run as soon as possible, when the changes of the request are saved.
    #[track_caller]
    pub fn enqueue(&self, input: &T) -> Result<()> {
        self.queued().enqueue(input)
    }

    /// Removes the waiting run with this key. `false` if there was none.
    #[track_caller]
    pub fn cancel(&self, key: &str) -> Result<bool> {
        let location = Location::caller();
        db::join(location)?;
        at(host::cancel(self.name, key), location)
    }
}

impl<T: Serialize> Queued<T> {
    pub fn at(mut self, time: Timestamp) -> Self {
        self.run_at = Some(time);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    #[track_caller]
    pub fn enqueue(self, input: &T) -> Result<()> {
        let location = Location::caller();
        let input = serde_json::to_string(input)?;
        db::join(location)?;
        let key = self.key.as_deref();
        let queued = host::enqueue(self.name, &input, self.run_at, key);
        at(queued, location)
    }
}

/// Which try of the running job this is, counted from 1.
pub fn attempt() -> u32 {
    ATTEMPT.get()
}

#[doc(hidden)]
pub fn handle<T: DeserializeOwned>(
    input: &str,
    attempt: u32,
    work: fn(T) -> Result<()>,
) -> Result<(), String> {
    ATTEMPT.set(attempt);
    let parsed = serde_json::from_str(input);
    crate::handler::run(move || {
        let input = parsed.map_err(|error| Error::internal(format_args!("job input: {error}")))?;
        work(input)
    })
}

#[doc(hidden)]
pub fn handle_empty(attempt: u32, work: fn() -> Result<()>) -> Result<(), String> {
    ATTEMPT.set(attempt);
    crate::handler::run(work)
}
