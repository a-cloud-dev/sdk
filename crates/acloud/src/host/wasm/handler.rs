use super::bindings::exports::acloud::http::handler as wit;
use super::services::blob;
use crate::http::{self, Method, Request};

struct Plugin;

fn method(found: wit::Method) -> Method {
    match found {
        wit::Method::Get => Method::Get,
        wit::Method::Head => Method::Head,
        wit::Method::Post => Method::Post,
        wit::Method::Put => Method::Put,
        wit::Method::Patch => Method::Patch,
        wit::Method::Delete => Method::Delete,
        wit::Method::Options => Method::Options,
    }
}

impl wit::Guest for Plugin {
    fn handle(request: wit::Request) -> wit::Response {
        let (body, upload) = match request.body {
            wit::Content::Bytes(bytes) => (bytes, None),
            wit::Content::Blob(found) => (Vec::new(), Some(blob(found))),
        };
        let answer = http::handle(Request {
            method: method(request.method),
            path: request.path,
            query: request.query,
            headers: if request.headers.is_empty() {
                Vec::new()
            } else {
                request
                    .headers
                    .into_iter()
                    .map(|header| (header.name, header.value))
                    .collect()
            },
            body,
            upload,
        });
        wit::Response {
            status: answer.status,
            headers: answer
                .headers
                .into_iter()
                .map(|(name, value)| wit::Header { name, value })
                .collect(),
            body: match answer.blob {
                Some(id) => wit::AnswerBody::Blob(id),
                None => wit::AnswerBody::Bytes(answer.body),
            },
        }
    }
}

super::bindings::export!(Plugin with_types_in super::bindings);
