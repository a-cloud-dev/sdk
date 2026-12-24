//! Requests and answers of routes.

mod extract;
mod respond;
mod router;

use std::ops::{Deref, DerefMut};

use serde::{Deserialize, Serialize};

use crate::blobs::Blob;

pub use extract::{FromRequest, PathValue};
pub use respond::Respond;
pub(crate) use router::refusal;
pub use router::{finished, handle, literal, path_value, placeholder};

/// The method of a request.
#[derive(serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Head,
    Post,
    Put,
    Patch,
    Delete,
    Options,
}

/// A request as the plugin sees it. The path starts after the plugin's address.
#[derive(Clone, Debug)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Request {
    pub method: Method,
    pub path: String,
    pub query: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    /// A body too large for `body`, which is then empty.
    pub upload: Option<Blob>,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

/// An answer. The server drops headers a plugin may not set.
#[derive(Clone, Debug)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    /// The id of a blob to answer with in place of `body`.
    pub blob: Option<String>,
}

impl Response {
    pub fn new(status: u16, content_type: &str, body: impl Into<Vec<u8>>) -> Self {
        Self {
            status,
            headers: vec![("content-type".to_owned(), content_type.to_owned())],
            body: body.into(),
            blob: None,
        }
    }

    /// Answers with the content of a blob, however large it is.
    pub fn blob(id: impl Into<String>, content_type: &str) -> Self {
        Self {
            blob: Some(id.into()),
            ..Self::new(200, content_type, Vec::new())
        }
    }

    pub fn empty(status: u16) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: Vec::new(),
            blob: None,
        }
    }
}

/// A JSON body, of a request or of an answer. In a table it is a column that
/// holds `T` as JSON.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Json<T>(pub T);

impl<T> Deref for Json<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> DerefMut for Json<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

/// The parameters after `?` in the address.
#[derive(Clone, Debug)]
pub struct Query<T>(pub T);

impl<T> Deref for Query<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

/// Which part of a list is asked for: `?offset=0&limit=50`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page {
    pub offset: u32,
    pub limit: u32,
}

impl Page {
    pub const DEFAULT_LIMIT: u32 = 50;
    pub const MAX_LIMIT: u32 = 200;
}

impl Default for Page {
    fn default() -> Self {
        Self {
            offset: 0,
            limit: Self::DEFAULT_LIMIT,
        }
    }
}
