use super::bindings::acloud::platform::http_client as wit;
use super::services::blob;
use super::{Answer, Fault, FaultKind};
use crate::fetch::{Body, Content, HeaderValue, Reply, Request};
use crate::http::Method;

fn method(found: Method) -> Answer<wit::Method> {
    Ok(match found {
        Method::Head => wit::Method::Head,
        Method::Post => wit::Method::Post,
        Method::Put => wit::Method::Put,
        Method::Patch => wit::Method::Patch,
        Method::Delete => wit::Method::Delete,
        Method::Get => wit::Method::Get,
        Method::Options => {
            let message = "OPTIONS cannot be sent to another server";
            return Err(Fault::new(FaultKind::Invalid, message));
        }
    })
}

fn header((name, value): (String, HeaderValue)) -> (String, wit::HeaderValue) {
    let value = match value {
        HeaderValue::Plain(text) => wit::HeaderValue::Plain(text),
        HeaderValue::Secret(name) => wit::HeaderValue::Secret(name),
        HeaderValue::Bearer(name) => wit::HeaderValue::Bearer(name),
        HeaderValue::Signed(name, claims) => wit::HeaderValue::BearerSigned((name, claims)),
    };
    (name, value)
}

pub(crate) fn send(request: Request) -> Answer<Reply> {
    let timeout = u32::try_from(request.timeout.as_millis()).unwrap_or(u32::MAX);
    let found = wit::send(&wit::Request {
        method: method(request.method)?,
        url: request.url,
        headers: request.headers.into_iter().map(header).collect(),
        body: match request.body {
            Body::Empty => wit::Body::Empty,
            Body::Bytes(bytes) => wit::Body::Bytes(bytes),
            Body::Blob(id) => wit::Body::Blob(id),
        },
        timeout_ms: timeout,
    })?;
    Ok(Reply {
        status: found.status,
        headers: found.headers,
        content: match found.body {
            wit::Content::Bytes(bytes) => Content::Bytes(bytes),
            wit::Content::Blob(found) => Content::Blob(blob(found)),
        },
    })
}
