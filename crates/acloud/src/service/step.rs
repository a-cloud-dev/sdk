use std::future::{Future, IntoFuture, poll_fn};
use std::panic::Location;
use std::pin::Pin;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::connection::SignedIn;
use super::hall;
use crate::error::ErrorKind;
use crate::{Error, Result, host, log};

const LOG: &str = "acloud:log";

/// A call of a `#[step]` function. Await it, with [`by`](Self::by) for the
/// person who signed in.
#[must_use = "a step runs when it is awaited"]
pub struct Step<T> {
    name: &'static str,
    input: Result<Vec<u8>>,
    by: Option<u64>,
    location: &'static Location<'static>,
    answer: std::marker::PhantomData<fn() -> T>,
}

impl<T> Step<T> {
    #[doc(hidden)]
    #[track_caller]
    pub fn new(name: &'static str, input: &impl Serialize) -> Self {
        Self {
            name,
            input: serde_json::to_vec(input).map_err(Error::internal),
            by: None,
            location: Location::caller(),
            answer: std::marker::PhantomData,
        }
    }

    /// Runs the step as this person: `me()` answers, and the server asks before
    /// every step whether they may still use the plugin.
    pub fn by(mut self, person: &SignedIn) -> Self {
        self.by = Some(person.connection);
        self
    }
}

/// What the server answers to a step, or to anything else it numbers like one.
pub(super) async fn answered(step: u64) -> Result<Vec<u8>, String> {
    let begun = Begun(step);
    hall::begin_step(begun.0);
    poll_fn(|context| hall::poll_step(begun.0, context.waker())).await
}

struct Begun(u64);

impl Drop for Begun {
    fn drop(&mut self) {
        hall::forget_step(self.0);
    }
}

impl<T: DeserializeOwned + 'static> IntoFuture for Step<T> {
    type Output = Result<T>;
    type IntoFuture = Pin<Box<dyn Future<Output = Result<T>>>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let answer = answered(host::part_step(self.name, &self.input?, self.by)).await;
            let bytes = answer.map_err(|reason| {
                let detail = format!("{}: step {}: {reason}", self.location, self.name);
                Error::of(ErrorKind::Unavailable).with_detail(detail)
            })?;
            let answer: Result<T, Refusal> = serde_json::from_slice(&bytes)?;
            answer.map_err(Error::from)
        })
    }
}

/// An error on its way from a step to the connection. Its detail stays behind in
/// the log.
#[derive(Serialize, Deserialize)]
struct Refusal {
    status: u16,
    message: String,
}

const KINDS: [ErrorKind; 7] = [
    ErrorKind::NotFound,
    ErrorKind::Denied,
    ErrorKind::Invalid,
    ErrorKind::Conflict,
    ErrorKind::Limit,
    ErrorKind::Unavailable,
    ErrorKind::Internal,
];

impl From<Refusal> for Error {
    fn from(found: Refusal) -> Self {
        let kind = KINDS.into_iter().find(|kind| kind.status() == found.status);
        Self::new(kind.unwrap_or(ErrorKind::Internal), found.message)
    }
}

/// What a step answers with.
pub trait Answer {
    type Value: Serialize + DeserializeOwned + 'static;

    #[doc(hidden)]
    fn result(self) -> Result<Self::Value>;
}

impl<T: Serialize + DeserializeOwned + 'static> Answer for Result<T> {
    type Value = T;

    fn result(self) -> Result<T> {
        self
    }
}

/// Runs a step the way a request runs: saved if it succeeds, undone if not.
#[doc(hidden)]
pub fn answer<I: DeserializeOwned, A: Answer>(
    input: &[u8],
    work: impl FnOnce(I) -> A,
) -> Result<Vec<u8>, String> {
    let input: I = serde_json::from_slice(input).map_err(|error| error.to_string())?;
    let ran = crate::db::run(false, || work(input).result());
    let answer = ran.map_err(|error| Refusal {
        status: error.kind().status(),
        message: crate::handler::failed(error),
    });
    serde_json::to_vec(&answer).map_err(|error| error.to_string())
}

/// A step every plugin has: the running part has no log, so it hands its lines on.
#[doc(hidden)]
pub fn own(name: &str, input: &[u8]) -> Option<Result<Vec<u8>, String>> {
    (name == LOG).then(|| {
        answer(input, |(level, text): (u8, String)| {
            let level = match level {
                0 => log::Level::Debug,
                1 => log::Level::Info,
                2 => log::Level::Warn,
                _ => log::Level::Error,
            };
            log::write(level, &text, &[]);
            Ok(())
        })
    })
}

pub(crate) fn log_later(level: log::Level, message: &str, fields: &[(&str, &str)]) {
    let level: u8 = match level {
        log::Level::Debug => 0,
        log::Level::Info => 1,
        log::Level::Warn => 2,
        log::Level::Error => 3,
    };
    let mut text = message.to_owned();
    for (name, value) in fields {
        text.push_str(&format!(" {name}={value}"));
    }
    if let Ok(input) = serde_json::to_vec(&(level, text)) {
        host::part_step(LOG, &input, None);
    }
}
