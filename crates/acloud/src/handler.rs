use crate::{Error, Result, db, log};

/// Runs a handler like a request: changes are kept if it succeeds. A failure is
/// told to the server, which tries again later.
pub(crate) fn run(work: impl FnOnce() -> Result<()>) -> Result<(), String> {
    db::run(false, work).map_err(failed)
}

pub(crate) fn failed(error: Error) -> String {
    if let Some(detail) = error.detail() {
        log::write(log::Level::Error, "a handler failed", &[("detail", detail)]);
    }
    error.message().to_owned()
}
