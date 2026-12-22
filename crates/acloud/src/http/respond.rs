use serde::Serialize;

use super::{Json, Response};
use crate::Result;

/// What a route may return.
#[diagnostic::on_unimplemented(
    message = "a route cannot return `{Self}`",
    note = "return Result<Json<T>>, Result<Response> or Result<()>"
)]
pub trait Respond {
    fn respond(self) -> Result<Response>;
}

impl<T: Serialize> Respond for Result<Json<T>> {
    fn respond(self) -> Result<Response> {
        let Json(value) = self?;
        let body = serde_json::to_vec(&value)?;
        Ok(Response::new(200, "application/json", body))
    }
}

impl Respond for Result<Response> {
    fn respond(self) -> Result<Response> {
        self
    }
}

impl Respond for Result<()> {
    fn respond(self) -> Result<Response> {
        self.map(|()| Response::empty(204))
    }
}
