//! Asks other servers. Which servers is approved by the administrator.
//!
//! ```ignore
//! let weather: Weather = fetch::get("https://example.org/today").send()?.json()?;
//! ```

use std::panic::Location;
use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::blobs::Blob;
use crate::http::Method;
use crate::{Error, Result, error::at, host};

const TIMEOUT: Duration = Duration::from_secs(10);

/// A header value. A secret is filled in by the server.
#[derive(serde::Serialize, Clone, Debug, PartialEq, Eq)]
pub enum HeaderValue {
    Plain(String),
    Secret(String),
    Bearer(String),
    /// Name of the key and the claims.
    Signed(String, String),
}

#[derive(serde::Serialize, Clone, Debug, PartialEq, Eq)]
pub enum Body {
    Empty,
    Bytes(Vec<u8>),
    Blob(String),
}

/// A request being written.
#[derive(serde::Serialize, Clone, Debug, PartialEq, Eq)]
#[must_use = "nothing is sent until send"]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Request {
    pub method: Method,
    pub url: String,
    pub headers: Vec<(String, HeaderValue)>,
    pub body: Body,
    pub timeout: Duration,
}

/// Small answers arrive in memory, large ones as a blob.
#[derive(serde::Serialize, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum Content {
    Bytes(Vec<u8>),
    Blob(Blob),
}

#[derive(serde::Serialize, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub content: Content,
}

pub fn request(method: Method, url: impl Into<String>) -> Request {
    Request {
        method,
        url: url.into(),
        headers: Vec::new(),
        body: Body::Empty,
        timeout: TIMEOUT,
    }
}

pub fn get(url: impl Into<String>) -> Request {
    request(Method::Get, url)
}

pub fn post(url: impl Into<String>) -> Request {
    request(Method::Post, url)
}

impl Request {
    pub fn header(mut self, name: &str, value: impl Into<String>) -> Self {
        let value = HeaderValue::Plain(value.into());
        self.headers.push((name.to_owned(), value));
        self
    }

    /// A header whose value is the secret of this name.
    pub fn secret_header(mut self, name: &str, secret: &str) -> Self {
        let value = HeaderValue::Secret(secret.to_owned());
        self.headers.push((name.to_owned(), value));
        self
    }

    /// `Authorization: Bearer` with the secret of this name.
    pub fn bearer(mut self, secret: &str) -> Self {
        let value = HeaderValue::Bearer(secret.to_owned());
        self.headers.push(("authorization".to_owned(), value));
        self
    }

    /// `Authorization: Bearer` with a token signed with the key `name`, as by
    /// [`sign_jwt`](crate::secrets::sign_jwt). A `[signing]` key works for the
    /// servers the administrator entered, a `[secrets]` key for its own server.
    pub fn bearer_signed(mut self, name: &str, claims: &impl Serialize) -> Self {
        let claims = serde_json::to_string(claims).unwrap_or_default();
        let value = HeaderValue::Signed(name.to_owned(), claims);
        self.headers.push(("authorization".to_owned(), value));
        self
    }

    pub fn body(mut self, bytes: impl Into<Vec<u8>>) -> Self {
        self.body = Body::Bytes(bytes.into());
        self
    }

    pub fn blob(mut self, content: &Blob) -> Self {
        self.body = Body::Blob(content.id.clone());
        self
    }

    pub fn json(self, value: &impl Serialize) -> Result<Self> {
        let body = serde_json::to_vec(value)?;
        Ok(self.header("content-type", "application/json").body(body))
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// A status such as 404 is an answer, not an error.
    #[track_caller]
    pub fn send(self) -> Result<Reply> {
        at(host::send(self), Location::caller())
    }
}

impl Reply {
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// The whole body in memory.
    #[track_caller]
    pub fn bytes(&self) -> Result<Vec<u8>> {
        match &self.content {
            Content::Bytes(bytes) => Ok(bytes.clone()),
            Content::Blob(blob) => blob.bytes(),
        }
    }

    #[track_caller]
    pub fn text(&self) -> Result<String> {
        String::from_utf8(self.bytes()?).map_err(Error::internal)
    }

    /// The body of a successful answer read as JSON.
    #[track_caller]
    pub fn json<T: DeserializeOwned>(&self) -> Result<T> {
        if !self.is_success() {
            let status = self.status;
            return Err(Error::internal(format_args!(
                "the server answered {status}"
            )));
        }
        Ok(serde_json::from_slice(&self.bytes()?)?)
    }
}
