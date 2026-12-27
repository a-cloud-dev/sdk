use acloud::http::Response;
use acloud::{Error, ErrorKind};

use crate::name::Name;
use crate::xml::{escape_into, text_element};

pub(crate) const XML: &str = "application/xml; charset=utf-8";

/// An answer that says no, as programs expect it.
///
/// Who may not see a thing gets [`not_found`](Self::not_found), so that nothing
/// is told about it; who may see it but not write it gets
/// [`forbidden`](Self::forbidden).
#[derive(Debug)]
pub struct Refusal {
    status: u16,
    exception: &'static str,
    message: String,
    condition: Option<Name>,
}

pub type Answer<T> = Result<T, Refusal>;

impl Refusal {
    pub fn new(status: u16, exception: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            exception,
            message: message.into(),
            condition: None,
        }
    }

    /// Names the condition of the protocol that was not met.
    pub fn naming(self, condition: Name) -> Self {
        Self {
            condition: Some(condition),
            ..self
        }
    }

    pub fn status(&self) -> u16 {
        self.status
    }

    pub fn not_found() -> Self {
        Self::new(404, "NotFound", "File not found")
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::new(403, "Forbidden", message)
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(409, "Conflict", message)
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(400, "BadRequest", message)
    }

    pub fn precondition(message: impl Into<String>) -> Self {
        Self::new(412, "PreconditionFailed", message)
    }

    pub fn not_implemented(message: impl Into<String>) -> Self {
        Self::new(501, "NotImplemented", message)
    }

    pub fn not_allowed(message: impl Into<String>) -> Self {
        Self::new(405, "MethodNotAllowed", message)
    }

    pub fn full(message: impl Into<String>) -> Self {
        Self::new(507, "InsufficientStorage", message)
    }

    pub fn too_large(limit: usize) -> Self {
        let message = format!("The request body is larger than {} KiB", limit / 1024);
        Self::new(413, "PayloadTooLarge", message)
    }

    pub(crate) fn unknown_token() -> Self {
        let name = Name::new(crate::DAV, "d:valid-sync-token");
        Self::forbidden("The sync token is not valid").naming(name)
    }

    pub(crate) fn endless_depth() -> Self {
        let name = Name::new(crate::DAV, "d:propfind-finite-depth");
        Self::forbidden("Depth infinity not supported").naming(name)
    }

    pub(crate) fn response(self, namespaces: &[(&str, &str)], allow: &str) -> Response {
        let mut body = String::from(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<d:error xmlns:d=\"DAV:\" xmlns:s=\"http://sabredav.org/ns\"",
        );
        for (prefix, namespace) in namespaces {
            body.push_str(" xmlns:");
            body.push_str(prefix);
            body.push_str("=\"");
            escape_into(&mut body, namespace);
            body.push('"');
        }
        body.push('>');
        let exception = format!("Sabre\\DAV\\Exception\\{}", self.exception);
        text_element(&mut body, "s:exception", &exception);
        text_element(&mut body, "s:message", &self.message);
        if let Some(condition) = self.condition {
            body.push('<');
            body.push_str(condition.tag);
            body.push_str("/>");
        }
        body.push_str("</d:error>\n");
        let mut response = Response::new(self.status, XML, body);
        let extra = match self.status {
            405 => Some(("allow", allow)),
            429 | 503 => Some(("retry-after", "60")),
            _ => None,
        };
        let extra = extra.map(|(name, value)| (name.to_owned(), value.to_owned()));
        response.headers.extend(extra);
        response
    }
}

impl From<Error> for Refusal {
    fn from(error: Error) -> Self {
        match error.kind() {
            ErrorKind::NotFound => Self::not_found(),
            ErrorKind::Denied => Self::forbidden("Permission denied"),
            ErrorKind::Invalid => Self::bad_request(error.message()),
            ErrorKind::Conflict => Self::conflict(error.message()),
            ErrorKind::Limit => Self::new(429, "TooManyRequests", error.message()),
            ErrorKind::Unavailable => {
                let message = "The server is busy, try again shortly";
                Self::new(503, "ServiceUnavailable", message)
            }
            _ => {
                acloud::log::error!("{error}");
                Self::new(500, "Internal", "Internal Server Error")
            }
        }
    }
}
