use std::borrow::Cow;

use super::Table;
use crate::Value;

/// What a query on `T` can answer with: the whole row, or a struct that
/// derives [`Fields`](derive@crate::Fields) and names the columns it wants.
pub trait Fields<T: Table>: Sized {
    #[doc(hidden)]
    fn select_statement() -> Cow<'static, str>;
    #[doc(hidden)]
    fn selected_from_row(row: Vec<Value>) -> Option<Self>;
}

impl<T: Table> Fields<T> for T {
    fn select_statement() -> Cow<'static, str> {
        Cow::Borrowed(T::SELECT)
    }

    fn selected_from_row(row: Vec<Value>) -> Option<Self> {
        T::from_row(row)
    }
}

/// Holds only for a type and itself, to say which column differs.
#[doc(hidden)]
#[diagnostic::on_unimplemented(
    message = "in the table `{Table}` the column `{Column}` is `{Self}`, not `{Wanted}`",
    label = "not the type of the column"
)]
pub trait StoredAs<Wanted, Table, Column> {}

impl<Value, Table, Column> StoredAs<Value, Table, Column> for Value {}

#[doc(hidden)]
pub fn narrowed(columns: &[&str], select: &'static str) -> Cow<'static, str> {
    let from = select.find(" FROM ").map_or("", |at| &select[at..]);
    let list: Vec<String> = columns.iter().map(|name| format!("\"{name}\"")).collect();
    Cow::Owned(format!("SELECT {}{from}", list.join(", ")))
}
