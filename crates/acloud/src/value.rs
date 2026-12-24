use std::fmt;
use std::str::FromStr;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::http::Json;
use crate::{Error, Result, Timestamp, Uuid};

#[cfg(target_family = "wasm")]
pub use crate::host::{Kind, Value};

/// The type of a column.
#[cfg(not(target_family = "wasm"))]
#[derive(serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum Kind {
    Boolean,
    Int32,
    Int64,
    Double,
    Text,
    Bytes,
    Uuid,
    Json,
    Timestamp,
}

/// A value on its way to or from the database.
#[cfg(not(target_family = "wasm"))]
#[derive(serde::Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum Value {
    Null(Kind),
    Boolean(bool),
    Int32(i32),
    Int64(i64),
    Double(f64),
    Text(String),
    Bytes(Vec<u8>),
    Uuid(String),
    Json(String),
    Timestamp(i64),
}

/// A type that can be stored in a column.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be a column",
    label = "not a column type",
    note = "use bool, i32, i64, f64, String, Vec<u8>, Timestamp, Uuid, Json<T>, Id, or Option of these"
)]
pub trait Field: Sized {
    const KIND: Kind;

    fn into_value(self) -> Value;

    /// `None` if the value is of another type.
    fn from_value(value: Value) -> Option<Self>;
}

macro_rules! plain_field {
    ($($type:ty => $case:ident),*) => {$(
        impl Field for $type {
            const KIND: Kind = Kind::$case;

            #[inline]
            fn into_value(self) -> Value {
                Value::$case(self)
            }

            #[inline]
            fn from_value(value: Value) -> Option<Self> {
                match value {
                    Value::$case(found) => Some(found),
                    _ => None,
                }
            }
        }
    )*};
}

plain_field!(
    bool => Boolean,
    i32 => Int32,
    i64 => Int64,
    f64 => Double,
    String => Text,
    Vec<u8> => Bytes
);

impl Field for Timestamp {
    const KIND: Kind = Kind::Timestamp;

    #[inline]
    fn into_value(self) -> Value {
        Value::Timestamp(self.unix_micros())
    }

    #[inline]
    fn from_value(value: Value) -> Option<Self> {
        match value {
            Value::Timestamp(micros) => Some(Self::from_unix_micros(micros)),
            _ => None,
        }
    }
}

impl Field for Uuid {
    const KIND: Kind = Kind::Uuid;

    fn into_value(self) -> Value {
        Value::Uuid(self.to_string())
    }

    fn from_value(value: Value) -> Option<Self> {
        match value {
            Value::Uuid(text) => text.parse().ok(),
            _ => None,
        }
    }
}

/// A value the server cannot write as JSON is sent as empty text, which the
/// database refuses.
impl<T: Serialize + DeserializeOwned> Field for Json<T> {
    const KIND: Kind = Kind::Json;

    fn into_value(self) -> Value {
        Value::Json(serde_json::to_string(&self.0).unwrap_or_default())
    }

    fn from_value(value: Value) -> Option<Self> {
        match value {
            Value::Json(text) => serde_json::from_str(&text).ok().map(Json),
            _ => None,
        }
    }
}

impl<T: Field> Field for Option<T> {
    const KIND: Kind = T::KIND;

    #[inline]
    fn into_value(self) -> Value {
        self.map_or(Value::Null(T::KIND), T::into_value)
    }

    #[inline]
    fn from_value(value: Value) -> Option<Self> {
        match value {
            Value::Null(_) => Some(None),
            other => T::from_value(other).map(Some),
        }
    }
}

macro_rules! number_type {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(
            Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(i64);

        impl $name {
            pub fn get(self) -> i64 {
                self.0
            }
        }

        impl From<i64> for $name {
            fn from(value: i64) -> Self {
                Self(value)
            }
        }

        impl From<$name> for i64 {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }

        impl FromStr for $name {
            type Err = Error;

            fn from_str(text: &str) -> Result<Self> {
                text.parse().map(Self).map_err(|_| Error::not_found())
            }
        }

        impl Field for $name {
            const KIND: Kind = Kind::Int64;

            #[inline]
            fn into_value(self) -> Value {
                Value::Int64(self.0)
            }

            #[inline]
            fn from_value(value: Value) -> Option<Self> {
                i64::from_value(value).map(Self)
            }
        }
    };
}

number_type!(
    /// The key of a row. The database assigns it.
    Id
);
number_type!(
    /// Counts the changes of a row, so that one change cannot silently replace another.
    Version
);
