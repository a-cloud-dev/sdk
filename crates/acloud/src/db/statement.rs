//! SQL of your own, for what the queries of a table cannot say: joins, common
//! table expressions and sums. The server runs `SELECT`, `INSERT`, `UPDATE`,
//! `DELETE` and `MERGE` with a fixed list of functions, and so does the test kit.
//!
//! ```ignore
//! let open: Vec<(String, i64)> = db::statement(
//!     r#"SELECT p."name", count(n."id") FROM "project" p
//!        JOIN "note" n ON n."project" = p."id" WHERE n."done" = $1
//!        GROUP BY p."name""#,
//! )
//! .bind(false)
//! .rows()?;
//! ```

use std::panic::Location;

use crate::db::conflict::targets;
use crate::db::{Table, join, unexpected_row};
use crate::error::at;
use crate::{Field, Result, Value, host};

/// A statement with `$1`, `$2` and so on for its values. The text is fixed in
/// the code, so what a person typed can only arrive as a value.
#[must_use = "nothing runs until rows, one or execute"]
pub struct Statement {
    text: &'static str,
    values: Vec<Value>,
}

/// Starts a statement.
pub fn statement(text: &'static str) -> Statement {
    Statement {
        text,
        values: Vec::new(),
    }
}

/// What one row of an answer can be read as: a table of the plugin whose
/// columns are selected in order, or a tuple of column types.
pub trait FromRow: Sized {
    #[doc(hidden)]
    fn read_row(row: Vec<Value>) -> Option<Self>;
}

impl<T: Table> FromRow for T {
    fn read_row(row: Vec<Value>) -> Option<Self> {
        T::from_row(row)
    }
}

macro_rules! tuple {
    ($($name:ident),+) => {
        impl<$($name: Field),+> FromRow for ($($name,)+) {
            fn read_row(row: Vec<Value>) -> Option<Self> {
                let mut row = row.into_iter();
                let found = ($($name::from_value(row.next()?)?,)+);
                row.next().is_none().then_some(found)
            }
        }
    };
}

tuple!(A);
tuple!(A, B);
tuple!(A, B, C);
tuple!(A, B, C, D);
tuple!(A, B, C, D, E);
tuple!(A, B, C, D, E, F);
tuple!(A, B, C, D, E, F, G);
tuple!(A, B, C, D, E, F, G, H);
tuple!(A, B, C, D, E, F, G, H, I);
tuple!(A, B, C, D, E, F, G, H, I, J);
tuple!(A, B, C, D, E, F, G, H, I, J, K);
tuple!(A, B, C, D, E, F, G, H, I, J, K, L);
tuple!(A, B, C, D, E, F, G, H, I, J, K, L, M);
tuple!(A, B, C, D, E, F, G, H, I, J, K, L, M, N);
tuple!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O);
tuple!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);

/// Whether a statement changes something or locks rows. Such a statement runs
/// in the transaction of the request.
fn changes(text: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .any(|word| {
            ["insert", "update", "delete", "merge"]
                .iter()
                .any(|verb| word.eq_ignore_ascii_case(verb))
        })
}

impl Statement {
    /// The value of the next placeholder.
    pub fn bind(mut self, value: impl Field) -> Self {
        self.values.push(value.into_value());
        self
    }

    /// Every row of the answer.
    #[track_caller]
    pub fn rows<R: FromRow>(self) -> Result<Vec<R>> {
        let location = Location::caller();
        if changes(self.text) {
            join(location)?;
        }
        let answer = at(host::query(&targets(self.text), &self.values), location)?;
        let rows = answer.rows.into_iter().map(R::read_row);
        rows.collect::<Option<Vec<R>>>().ok_or_else(unexpected_row)
    }

    /// The first row, if there is one.
    #[track_caller]
    pub fn one<R: FromRow>(self) -> Result<Option<R>> {
        Ok(self.rows()?.into_iter().next())
    }

    /// Runs a change and says how many rows it touched.
    #[track_caller]
    pub fn execute(self) -> Result<u64> {
        let location = Location::caller();
        join(location)?;
        at(host::execute(&targets(self.text), &self.values), location)
    }
}
