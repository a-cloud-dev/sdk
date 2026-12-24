use serde::Serialize;

use super::{Method, PathValue, Request, Response};
use crate::meta::{Found, MAX_PLACEHOLDERS, Route};
use crate::{Error, ErrorKind, Result, db, log};

/// What is left of a path after the slashes in front of it.
#[inline(always)]
fn next(rest: &str) -> &str {
    let slashes = rest.bytes().take_while(|byte| *byte == b'/').count();
    rest.get(slashes..).unwrap_or_default()
}

/// Matches one fixed part of a path and returns what follows.
#[doc(hidden)]
#[inline(always)]
pub fn literal<'p>(rest: &'p str, word: &str) -> Option<&'p str> {
    let after = next(rest).strip_prefix(word)?;
    matches!(after.as_bytes().first(), None | Some(b'/')).then_some(after)
}

/// Takes one part of a path and returns it with what follows.
#[doc(hidden)]
#[inline(always)]
pub fn placeholder(rest: &str) -> Option<(&str, &str)> {
    let rest = next(rest);
    let end = rest.bytes().position(|byte| byte == b'/');
    let parts = rest.split_at_checked(end.unwrap_or(rest.len()))?;
    (!parts.0.is_empty()).then_some(parts)
}

/// Whether nothing but slashes is left.
#[doc(hidden)]
#[inline(always)]
pub fn finished(rest: &str) -> bool {
    next(rest).is_empty()
}

struct Matched<'r> {
    route: &'static Route,
    values: Found<'r>,
}

fn find(request: &Request) -> Option<Matched<'_>> {
    let mut best: Option<Matched<'_>> = None;
    for route in inventory::iter::<Route> {
        let beaten = best
            .as_ref()
            .is_some_and(|held| held.route.placeholders <= route.placeholders);
        if route.method != request.method || beaten {
            continue;
        }
        let mut values = [""; MAX_PLACEHOLDERS];
        if (route.matches)(&request.path, &mut values) {
            best = Some(Matched { route, values });
        }
    }
    best
}

/// Whether the path exists for some other method.
fn is_known(path: &str, asked: Method) -> bool {
    let mut values = [""; MAX_PLACEHOLDERS];
    inventory::iter::<Route>
        .into_iter()
        .any(|route| route.method != asked && (route.matches)(path, &mut values))
}

#[doc(hidden)]
pub fn path_value<T: PathValue>(values: &[&str], at: usize) -> Result<T> {
    T::parse(values.get(at).ok_or_else(Error::not_found)?)
}

#[derive(Serialize)]
struct Refusal<'e> {
    error: &'e str,
}

pub(crate) fn refusal(error: Error) -> Response {
    if let Some(detail) = error.detail() {
        log::write(log::Level::Error, "a request failed", &[("detail", detail)]);
    }
    let status = error.kind().status();
    let refusal = Refusal {
        error: error.message(),
    };
    let body = serde_json::to_vec(&refusal).unwrap_or_default();
    Response::new(status, "application/json", body)
}

/// Answers a request with the matching route.
pub fn handle(request: Request) -> Response {
    let outcome = match find(&request) {
        Some(Matched { route, values }) => {
            db::run(route.read_only, || (route.handler)(&request, &values))
        }
        None if is_known(&request.path, request.method) => return Response::empty(405),
        None => Err(Error::of(ErrorKind::NotFound)),
    };
    outcome.unwrap_or_else(refusal)
}
