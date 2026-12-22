use std::cell::Cell;
use std::panic::Location;

use crate::host::{self, Fault};
use crate::{Error, Result};

type Finish = fn(bool) -> Result<(), Fault>;

#[derive(Clone, Copy, Default)]
struct State {
    read_only: bool,
    open: Option<Finish>,
}

thread_local! {
    static STATE: Cell<State> = const { Cell::new(State { read_only: false, open: None }) };
}

fn finish(commit: bool) -> Result<(), Fault> {
    if commit {
        host::commit()
    } else {
        host::rollback()
    }
}

pub(crate) fn join(location: &Location<'_>) -> Result<()> {
    changing(location)?;
    let state = STATE.get();
    if state.open.is_none() {
        host::begin().map_err(|fault| Error::from_fault(fault, location))?;
        STATE.set(State {
            open: Some(finish),
            ..state
        });
    }
    Ok(())
}

fn end(commit: bool, location: &Location<'_>) -> Result<()> {
    let state = STATE.get();
    STATE.set(State {
        open: None,
        ..state
    });
    match state.open {
        Some(finish) => finish(commit).map_err(|fault| Error::from_fault(fault, location)),
        None => Ok(()),
    }
}

/// Refuses a change in a read_only route.
pub(crate) fn changing(location: &Location<'_>) -> Result<()> {
    if STATE.get().read_only {
        return Err(Error::internal(format_args!(
            "{location}: this route is read_only and cannot change data"
        )));
    }
    Ok(())
}

/// Keeps the changes made so far, even if something fails later.
///
/// Needed before calling another plugin after a change.
#[track_caller]
pub fn save() -> Result<()> {
    end(true, Location::caller())
}

pub(crate) fn before_call(name: &str, location: &Location<'_>) -> Result<()> {
    if STATE.get().open.is_none() {
        return Ok(());
    }
    Err(Error::internal(format_args!(
        "{location}: {name} cannot be called while changes are unsaved. \
         Call it before the first change, or call acloud::db::save() first."
    )))
}

/// Runs a request: changes are kept when `work` succeeds and undone when it fails.
///
/// With `read_only` nothing can be changed. Reads never start a transaction.
#[track_caller]
pub fn run<T>(read_only: bool, work: impl FnOnce() -> Result<T>) -> Result<T> {
    let location = Location::caller();
    STATE.set(State {
        read_only,
        open: None,
    });
    let outcome = work();
    let ended = end(outcome.is_ok(), location);
    STATE.set(State::default());
    match outcome {
        Ok(value) => ended.map(|()| value),
        Err(error) => Err(error),
    }
}
