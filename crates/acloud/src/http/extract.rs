use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::{Json, Page, Query, Request};
use crate::blobs::{self, Blob};
use crate::{Error, Id, Result, Uuid};

/// Something a route can ask for besides values from its path.
#[diagnostic::on_unimplemented(
    message = "a route cannot take `{Self}`",
    note = "use Json<T>, Query<T>, Page, Blob or Request, or name the argument like a part of the path"
)]
pub trait FromRequest: Sized {
    fn from_request(request: &Request) -> Result<Self>;
}

impl<T: DeserializeOwned> FromRequest for Json<T> {
    fn from_request(request: &Request) -> Result<Self> {
        if request.upload.is_some() {
            let message = "the body is larger than 256 KiB: let the route take a `Blob`";
            return Err(Error::invalid(message));
        }
        serde_json::from_slice(&request.body)
            .map(Json)
            .map_err(|error| Error::invalid(format!("the body is not what is expected: {error}")))
    }
}

impl<T: DeserializeOwned> FromRequest for Query<T> {
    fn from_request(request: &Request) -> Result<Self> {
        serde_urlencoded::from_str(&request.query)
            .map(Query)
            .map_err(|error| {
                Error::invalid(format!("the address is not what is expected: {error}"))
            })
    }
}

#[derive(Deserialize)]
struct PageFields {
    offset: Option<u32>,
    limit: Option<u32>,
}

impl FromRequest for Page {
    fn from_request(request: &Request) -> Result<Self> {
        let Query(fields) = Query::<PageFields>::from_request(request)?;
        let limit = fields.limit.unwrap_or(Page::DEFAULT_LIMIT);
        Ok(Page {
            offset: fields.offset.unwrap_or(0),
            limit: limit.clamp(1, Page::MAX_LIMIT),
        })
    }
}

impl FromRequest for Blob {
    fn from_request(request: &Request) -> Result<Self> {
        match &request.upload {
            Some(upload) => Ok(upload.clone()),
            None => {
                let kind = request.header("content-type");
                let kind = kind.unwrap_or("application/octet-stream");
                blobs::store("upload", kind, &request.body)
            }
        }
    }
}

impl FromRequest for Request {
    fn from_request(request: &Request) -> Result<Self> {
        Ok(request.clone())
    }
}

/// A value that can stand in a path, such as `{id}`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be read from a path",
    note = "use Id, Uuid, i32, i64, u32, u64, bool or String"
)]
pub trait PathValue: Sized {
    fn parse(text: &str) -> Result<Self>;
}

macro_rules! parsed_values {
    ($($type:ty),*) => {$(
        impl PathValue for $type {
            fn parse(text: &str) -> Result<Self> {
                text.parse().map_err(|_| Error::not_found())
            }
        }
    )*};
}

parsed_values!(Id, Uuid, i32, i64, u32, u64, bool, String);
