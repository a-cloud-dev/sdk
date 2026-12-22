//! Values the database driver has no type for, in PostgreSQL's binary form.

use std::error::Error;

use postgres::types::private::BytesMut;
use postgres::types::{FromSql, IsNull, ToSql, Type, to_sql_checked};

use crate::{Timestamp, Uuid, Value};

/// Microseconds from 1970 to 2000, where PostgreSQL starts counting.
const POSTGRES_START: i64 = 946_684_800_000_000;
const JSONB_VERSION: u8 = 1;

/// Bytes of a parameter, or nothing for NULL.
#[derive(Debug)]
pub(super) struct Raw(pub(super) Option<Vec<u8>>);

impl Raw {
    /// Text that is no uuid is sent as it is, so that the database refuses it.
    pub(super) fn uuid(text: &str) -> Self {
        let parsed: Option<Uuid> = text.parse().ok();
        Self(Some(parsed.map_or_else(
            || text.as_bytes().to_vec(),
            |uuid| uuid.as_u128().to_be_bytes().to_vec(),
        )))
    }

    pub(super) fn json(text: &str) -> Self {
        let mut bytes = vec![JSONB_VERSION];
        bytes.extend_from_slice(text.as_bytes());
        Self(Some(bytes))
    }

    pub(super) fn timestamp(micros: i64) -> Self {
        let since = micros.saturating_sub(POSTGRES_START);
        Self(Some(since.to_be_bytes().to_vec()))
    }
}

impl ToSql for Raw {
    fn to_sql(&self, _: &Type, out: &mut BytesMut) -> Result<IsNull, Box<dyn Error + Sync + Send>> {
        match &self.0 {
            Some(bytes) => {
                out.extend_from_slice(bytes);
                Ok(IsNull::No)
            }
            None => Ok(IsNull::Yes),
        }
    }

    fn accepts(_: &Type) -> bool {
        true
    }

    to_sql_checked!();
}

pub(super) struct Found<'a>(pub(super) &'a [u8]);

impl<'a> FromSql<'a> for Found<'a> {
    fn from_sql(_: &Type, raw: &'a [u8]) -> Result<Self, Box<dyn Error + Sync + Send>> {
        Ok(Self(raw))
    }

    fn accepts(_: &Type) -> bool {
        true
    }
}

pub(super) fn read_uuid(bytes: &[u8]) -> Option<Value> {
    let number = u128::from_be_bytes(bytes.try_into().ok()?);
    Some(Value::Uuid(Uuid::from_u128(number).to_string()))
}

pub(super) fn read_text(bytes: &[u8]) -> Option<Value> {
    String::from_utf8(bytes.to_vec()).ok().map(Value::Json)
}

pub(super) fn read_jsonb(bytes: &[u8]) -> Option<Value> {
    read_text(bytes.strip_prefix(&[JSONB_VERSION])?)
}

pub(super) fn read_timestamp(bytes: &[u8]) -> Option<Value> {
    let since = i64::from_be_bytes(bytes.try_into().ok()?);
    let micros = since.saturating_add(POSTGRES_START);
    Some(Value::Timestamp(
        Timestamp::from_unix_micros(micros).unix_micros(),
    ))
}
