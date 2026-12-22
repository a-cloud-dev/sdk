//! Many rows in as few statements as the server's limits allow.

use std::fmt::Write;
use std::panic::Location;

use crate::db::{Table, unexpected_row, write};
use crate::{Error, Result, Value};

const MAX_TEXT: usize = 30 * 1024;
const MAX_VALUE_BYTES: usize = 200 * 1024;
const MAX_ROWS: usize = 1000;

/// The insert statement of one row, cut around its group of values.
struct Parts<'a> {
    head: &'a str,
    group: &'a str,
    returning: &'a str,
}

fn parts(insert: &str) -> Option<Parts<'_>> {
    let (head, rest) = insert.split_once(" VALUES (")?;
    let (group, returning) = rest.rsplit_once(") RETURNING ")?;
    Some(Parts {
        head,
        group,
        returning,
    })
}

#[derive(Default)]
struct Batch {
    groups: String,
    values: Vec<Value>,
    bytes: usize,
    rows: usize,
}

fn size(value: &Value) -> usize {
    16 + match value {
        Value::Text(text) | Value::Json(text) => text.len(),
        Value::Bytes(bytes) => bytes.len(),
        _ => 0,
    }
}

impl Batch {
    fn is_full_for(&self, parts: &Parts<'_>, bytes: usize) -> bool {
        let text = self.groups.len() + parts.group.len() * 2 + parts.returning.len();
        self.rows > 0
            && (self.rows >= MAX_ROWS
                || self.bytes + bytes > MAX_VALUE_BYTES
                || parts.head.len() + text > MAX_TEXT)
    }

    fn push(&mut self, parts: &Parts<'_>, row: &[Value], bytes: usize) {
        self.groups
            .push_str(if self.rows > 0 { ", (" } else { "(" });
        let mut next = self.values.len();
        for (at, item) in parts.group.split(", ").enumerate() {
            let comma = if at > 0 { ", " } else { "" };
            if item.starts_with('$') {
                next += 1;
                let _infallible = write!(self.groups, "{comma}${next}");
            } else {
                let _infallible = write!(self.groups, "{comma}{item}");
            }
        }
        self.groups.push(')');
        self.values.extend_from_slice(row);
        self.bytes += bytes;
        self.rows += 1;
    }

    fn store<T: Table>(
        &mut self,
        parts: &Parts<'_>,
        stored: &mut Vec<T>,
        location: &Location<'_>,
    ) -> Result<()> {
        let statement = format!(
            "{} VALUES {} RETURNING {}",
            parts.head, self.groups, parts.returning
        );
        let answer = write(&statement, &self.values, location)?;
        if answer.rows.len() != self.rows {
            return Err(Error::internal("not every row was stored"));
        }
        for row in answer.rows {
            stored.push(T::from_row(row).ok_or_else(unexpected_row)?);
        }
        *self = Self::default();
        Ok(())
    }
}

#[track_caller]
pub(super) fn insert_all<T: Table>(rows: impl Iterator<Item = T::New>) -> Result<Vec<T>> {
    let location = Location::caller();
    let mut stored = Vec::new();
    let Some(parts) = parts(T::INSERT) else {
        for new in rows {
            stored.push(T::insert(new)?);
        }
        return Ok(stored);
    };
    let mut batch = Batch::default();
    for new in rows {
        let values = T::new_values(new);
        let bytes = values.as_ref().iter().map(size).sum();
        if batch.is_full_for(&parts, bytes) {
            batch.store(&parts, &mut stored, location)?;
        }
        batch.push(&parts, values.as_ref(), bytes);
    }
    if batch.rows > 0 {
        batch.store(&parts, &mut stored, location)?;
    }
    Ok(stored)
}
