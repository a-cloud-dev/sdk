//! Tables, queries and the transaction of a request.

mod batch;
mod conflict;
mod fields;
mod query;
mod statement;
mod tx;

use std::panic::Location;

pub use fields::{Fields, StoredAs, narrowed};
pub use query::{Column, ColumnName, Condition, Select};
pub use statement::{FromRow, Statement, statement};
pub use tx::{attempt, run, save};
pub(crate) use tx::{before_call, changing, join};

use crate::host::{self, Rows};
use crate::sharing::Resource;
use crate::{Error, ErrorKind, Id, Result, Value};

/// A table of the plugin. Use `#[derive(Table)]`.
///
/// Every table has a field `id: Id`. A field of type [`Version`] makes changes
/// safe against each other.
pub trait Table: Sized {
    #[doc(hidden)]
    const NAME: &'static str;
    #[doc(hidden)]
    const COLUMNS: &'static [&'static str];
    #[doc(hidden)]
    const PLUGIN: &'static str;
    #[doc(hidden)]
    const INSERT: &'static str;
    #[doc(hidden)]
    const FIND: &'static str;
    #[doc(hidden)]
    const UPDATE: &'static str;
    #[doc(hidden)]
    const DELETE: &'static str;
    #[doc(hidden)]
    const DELETE_UNCHANGED: &'static str;
    #[doc(hidden)]
    const SELECT: &'static str;
    #[doc(hidden)]
    const COUNT: &'static str;

    /// The fields of a row before it is stored: all but `id` and the version.
    type New;

    #[doc(hidden)]
    type Inserted: AsRef<[Value]>;
    #[doc(hidden)]
    type Updated: AsRef<[Value]>;
    #[doc(hidden)]
    type Seen: AsRef<[Value]>;

    #[doc(hidden)]
    fn from_row(row: Vec<Value>) -> Option<Self>;
    #[doc(hidden)]
    fn new_values(new: Self::New) -> Self::Inserted;
    #[doc(hidden)]
    fn update_values(&self) -> Self::Updated;
    /// The key and, if there is one, the version as it was read.
    #[doc(hidden)]
    fn seen_values(&self) -> Self::Seen;
    #[doc(hidden)]
    fn key(&self) -> Id;

    /// Stores a new row and returns it with its id.
    #[track_caller]
    fn insert(new: impl Into<Self::New>) -> Result<Self> {
        let location = Location::caller();
        let values = Self::new_values(new.into());
        let rows = write(Self::INSERT, values.as_ref(), location)?;
        single::<Self>(rows)?.ok_or_else(|| Error::internal("no row was stored"))
    }

    /// Stores many rows and returns them in the same order. Use it instead of
    /// [`Table::insert`] in a loop: up to 1,000 rows are one call, and either
    /// all rows of a request are saved or none.
    #[track_caller]
    fn insert_all<I>(rows: I) -> Result<Vec<Self>>
    where
        I: IntoIterator,
        I::Item: Into<Self::New>,
    {
        batch::insert_all::<Self>(rows.into_iter().map(Into::into))
    }

    /// The row with this id, or an error with status 404.
    #[track_caller]
    fn get(id: Id) -> Result<Self> {
        Self::find(id)?.ok_or_else(Error::not_found)
    }

    /// The row with this id, if there is one.
    #[track_caller]
    fn find(id: Id) -> Result<Option<Self>> {
        let key = [Value::Int64(id.get())];
        single::<Self>(read(Self::FIND, &key, Location::caller())?)
    }

    /// Stores the changed fields. Fails with status 409 if the row was changed
    /// since it was read.
    #[track_caller]
    fn update(&self) -> Result<Self> {
        let location = Location::caller();
        let values = self.update_values();
        let rows = write(Self::UPDATE, values.as_ref(), location)?;
        match single::<Self>(rows)? {
            Some(row) => Ok(row),
            None => Err(unmatched::<Self>(self.key())?),
        }
    }

    /// Removes the row with this id, whatever its version.
    #[track_caller]
    fn delete(id: Id) -> Result<()> {
        let location = Location::caller();
        let key = [Value::Int64(id.get())];
        match write(Self::DELETE, &key, location)?.rows.first() {
            Some(_) => Ok(()),
            None => Err(Error::not_found()),
        }
    }

    /// Removes this row only if nobody changed it since it was read.
    #[track_caller]
    fn delete_if_unchanged(&self) -> Result<()> {
        let location = Location::caller();
        let values = self.seen_values();
        let statement = Self::DELETE_UNCHANGED;
        match write(statement, values.as_ref(), location)?.rows.first() {
            Some(_) => Ok(()),
            None => Err(unmatched::<Self>(self.key())?),
        }
    }

    /// Starts a query over all rows.
    fn query() -> Select<Self> {
        Select::new()
    }

    /// This row as a thing that can be shared.
    fn resource(&self) -> Resource {
        Resource::new(Self::PLUGIN, Self::NAME, self.key())
    }
}

fn unmatched<T: Table>(id: Id) -> Result<Error> {
    Ok(match T::find(id)? {
        Some(_) => Error::new(
            ErrorKind::Conflict,
            "changed by someone else, load it again",
        ),
        None => Error::not_found(),
    })
}

fn single<T: Table>(rows: Rows) -> Result<Option<T>> {
    match rows.rows.into_iter().next() {
        Some(row) => T::from_row(row).map(Some).ok_or_else(unexpected_row),
        None => Ok(None),
    }
}

/// The server answered with something the statement did not ask for.
#[cold]
pub(crate) fn unexpected_row() -> Error {
    Error::internal("the database returned a row that does not fit the table")
}

pub(crate) fn read(statement: &str, parameters: &[Value], location: &Location<'_>) -> Result<Rows> {
    host::query(statement, parameters).map_err(|fault| Error::from_fault(fault, location))
}

fn write(statement: &str, parameters: &[Value], location: &Location<'_>) -> Result<Rows> {
    join(location)?;
    read(statement, parameters, location)
}
