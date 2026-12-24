use std::marker::PhantomData;
use std::panic::Location;

use super::{Fields, Table, read, unexpected_row};
use crate::host::Rows;
use crate::http::{Json, Page};
use crate::{Error, Field, Result, Value};

/// A column of the table `T` holding values of type `V`.
///
/// `#[derive(Table)]` adds one constant per field, such as `Note::DONE`.
pub struct Column<T, V> {
    name: &'static str,
    table: PhantomData<fn() -> (T, V)>,
}

impl<T, V> Clone for Column<T, V> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T, V> Copy for Column<T, V> {}

/// One condition of a query.
#[derive(Clone, Debug)]
pub struct Condition<T> {
    column: &'static str,
    test: Test,
    table: PhantomData<fn() -> T>,
}

#[derive(Clone, Debug)]
enum Test {
    Compare(&'static str, Value),
    Null(bool),
    In(Vec<Value>),
    /// The keys as a JSON array, so that any number of them is one parameter.
    Keys(String),
}

impl<T, V: Field> Column<T, V> {
    #[doc(hidden)]
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            table: PhantomData,
        }
    }

    fn condition(self, test: Test) -> Condition<T> {
        Condition {
            column: self.name,
            test,
            table: PhantomData,
        }
    }

    fn compare(self, operator: &'static str, value: impl Into<V>) -> Condition<T> {
        let test = match value.into().into_value() {
            Value::Null(_) => Test::Null(operator == "="),
            value => Test::Compare(operator, value),
        };
        self.condition(test)
    }

    pub fn eq(self, value: impl Into<V>) -> Condition<T> {
        self.compare("=", value)
    }

    pub fn ne(self, value: impl Into<V>) -> Condition<T> {
        self.compare("<>", value)
    }

    pub fn lt(self, value: impl Into<V>) -> Condition<T> {
        self.compare("<", value)
    }

    pub fn le(self, value: impl Into<V>) -> Condition<T> {
        self.compare("<=", value)
    }

    pub fn gt(self, value: impl Into<V>) -> Condition<T> {
        self.compare(">", value)
    }

    pub fn ge(self, value: impl Into<V>) -> Condition<T> {
        self.compare(">=", value)
    }

    pub fn is_null(self) -> Condition<T> {
        self.condition(Test::Null(true))
    }

    pub fn is_not_null(self) -> Condition<T> {
        self.condition(Test::Null(false))
    }

    pub fn is_in<I: Into<V>>(self, values: impl IntoIterator<Item = I>) -> Condition<T> {
        let values = values.into_iter().map(|v| v.into().into_value()).collect();
        self.condition(Test::In(values))
    }
}

impl<T> Column<T, String> {
    /// Matches a pattern with `%` and `_`, ignoring nothing.
    pub fn like(self, pattern: impl Into<String>) -> Condition<T> {
        self.compare("LIKE", pattern.into())
    }
}

/// Something that names a column: a constant such as `Note::TITLE` or its text.
pub trait ColumnName<T> {
    #[doc(hidden)]
    fn resolve(self, columns: &[&'static str]) -> Option<&'static str>;
}

impl<T, V> ColumnName<T> for Column<T, V> {
    fn resolve(self, _columns: &[&'static str]) -> Option<&'static str> {
        Some(self.name)
    }
}

impl<T> ColumnName<T> for &str {
    fn resolve(self, columns: &[&'static str]) -> Option<&'static str> {
        columns.iter().find(|name| **name == self).copied()
    }
}

/// Room for the text of an ordinary query, so that building it grows nothing.
const STATEMENT_BYTES: usize = 192;

/// A query being built.
#[must_use = "a query does nothing until all, first, count or json"]
pub struct Select<T, R = T> {
    conditions: Vec<Condition<T>>,
    order: Vec<(&'static str, bool)>,
    page: Option<Page>,
    unknown_column: bool,
    answer: PhantomData<fn() -> (T, R)>,
}

impl<T: Table> Select<T> {
    pub(super) fn new() -> Self {
        Self {
            conditions: Vec::new(),
            order: Vec::new(),
            page: None,
            unknown_column: false,
            answer: PhantomData,
        }
    }
}

impl<T: Table, R: Fields<T>> Select<T, R> {
    /// Reads only the columns that `L` names, with the same filters, order and
    /// page.
    pub fn only<L: Fields<T>>(self) -> Select<T, L> {
        Select {
            conditions: self.conditions,
            order: self.order,
            page: self.page,
            unknown_column: self.unknown_column,
            answer: PhantomData,
        }
    }

    /// Keeps only rows that match. Several filters must all match.
    pub fn filter(mut self, condition: Condition<T>) -> Self {
        self.conditions.push(condition);
        self
    }

    /// Keeps only the rows on which the caller may do `action`, asking the server
    /// once for all of them. Rows count only if they were registered with
    /// [`Table::resource`].
    #[track_caller]
    pub fn allowed_to(self, action: &str) -> Result<Self> {
        let keys = crate::sharing::accessible(T::NAME, action)?;
        let keys: Vec<i64> = keys
            .iter()
            .filter_map(|held| held.id.parse().ok())
            .collect();
        let test = if keys.is_empty() {
            Test::In(Vec::new())
        } else {
            Test::Keys(serde_json::to_string(&keys)?)
        };
        Ok(self.filter(Condition {
            column: "id",
            test,
            table: PhantomData,
        }))
    }

    pub fn order_by(self, column: impl ColumnName<T>) -> Self {
        self.ordered(column, false)
    }

    pub fn order_by_desc(self, column: impl ColumnName<T>) -> Self {
        self.ordered(column, true)
    }

    fn ordered(mut self, column: impl ColumnName<T>, descending: bool) -> Self {
        match column.resolve(T::COLUMNS) {
            Some(name) => self.order.push((name, descending)),
            None => self.unknown_column = true,
        }
        self
    }

    pub fn page(mut self, page: Page) -> Self {
        self.page = Some(page);
        self
    }

    /// Every matching row. The server limits how many fit into one answer.
    #[track_caller]
    pub fn all(self) -> Result<Vec<R>> {
        let statement = R::select_statement();
        let rows = self.run(&statement, true, Location::caller())?;
        let found: Option<Vec<R>> = rows.rows.into_iter().map(R::selected_from_row).collect();
        found.ok_or_else(unexpected_row)
    }

    #[track_caller]
    pub fn first(mut self) -> Result<Option<R>> {
        let offset = self.page.map_or(0, |page| page.offset);
        self.page = Some(Page { offset, limit: 1 });
        Ok(self.all()?.into_iter().next())
    }

    /// How many rows match, ignoring order and page.
    #[track_caller]
    pub fn count(mut self) -> Result<i64> {
        let location = Location::caller();
        self.page = None;
        self.order.clear();
        let rows = self.run(T::COUNT, false, location)?;
        let first = rows.rows.into_iter().flatten().next();
        first.and_then(i64::from_value).ok_or_else(unexpected_row)
    }

    /// Every matching row as the answer of a route.
    #[track_caller]
    pub fn json(self) -> Result<Json<Vec<R>>> {
        self.all().map(Json)
    }

    fn run(mut self, start: &str, ordered: bool, location: &Location<'_>) -> Result<Rows> {
        let mut parameters = Vec::new();
        let conditions = std::mem::take(&mut self.conditions);
        let mut text = self.start(start)?;
        for (at, condition) in conditions.into_iter().enumerate() {
            text.push_str(if at == 0 { " WHERE " } else { " AND " });
            render(condition, &mut text, &mut parameters);
        }
        if ordered {
            push_order(&mut text, &self.order, self.page.is_some());
        }
        let Some(page) = self.page else {
            return read(&text, &parameters, location);
        };
        let at = parameters.len();
        text.push_str(" LIMIT ");
        push_marker(&mut text, at + 1);
        text.push_str(" OFFSET ");
        push_marker(&mut text, at + 2);
        let bounds = [
            Value::Int64(page.limit.into()),
            Value::Int64(page.offset.into()),
        ];
        if parameters.is_empty() {
            return read(&text, &bounds, location);
        }
        parameters.extend(bounds);
        read(&text, &parameters, location)
    }

    fn start(&self, start: &str) -> Result<String> {
        if self.unknown_column {
            return Err(Error::invalid("unknown sort field"));
        }
        let mut text = String::with_capacity(STATEMENT_BYTES);
        text.push_str(start);
        Ok(text)
    }
}

fn push_quoted(text: &mut String, column: &str) {
    text.push('"');
    text.push_str(column);
    text.push('"');
}

fn push_marker(text: &mut String, number: usize) {
    text.push('$');
    push_digits(text, number);
}

fn push_digits(text: &mut String, number: usize) {
    if number >= 10 {
        push_digits(text, number / 10);
    }
    text.push(char::from(b'0' + (number % 10) as u8));
}

fn push_direction(text: &mut String, column: &str, descending: bool) {
    push_quoted(text, column);
    text.push_str(if descending { " DESC" } else { " ASC" });
}

/// Writes the order, with `id` as a last tie-breaker so that pages are stable.
fn push_order(text: &mut String, order: &[(&'static str, bool)], paged: bool) {
    let needs_id = paged && !order.iter().any(|(name, _)| *name == "id");
    if order.is_empty() && !needs_id {
        return;
    }
    text.push_str(" ORDER BY ");
    for (at, (name, descending)) in order.iter().enumerate() {
        if at > 0 {
            text.push_str(", ");
        }
        push_direction(text, name, *descending);
    }
    if needs_id {
        if !order.is_empty() {
            text.push_str(", ");
        }
        push_direction(text, "id", false);
    }
}

fn marker(value: Value, text: &mut String, parameters: &mut Vec<Value>) {
    parameters.push(value);
    push_marker(text, parameters.len());
}

fn render<T>(condition: Condition<T>, text: &mut String, parameters: &mut Vec<Value>) {
    if let Test::In(values) = &condition.test
        && values.is_empty()
    {
        text.push_str("false");
        return;
    }
    push_quoted(text, condition.column);
    match condition.test {
        Test::Compare(operator, value) => {
            text.push(' ');
            text.push_str(operator);
            text.push(' ');
            marker(value, text, parameters);
        }
        Test::Null(true) => text.push_str(" IS NULL"),
        Test::Null(false) => text.push_str(" IS NOT NULL"),
        Test::Keys(keys) => {
            text.push_str(" IN (SELECT jsonb_array_elements_text(");
            marker(Value::Json(keys), text, parameters);
            text.push_str(")::bigint)");
        }
        Test::In(values) => {
            text.push_str(" IN (");
            for (at, value) in values.into_iter().enumerate() {
                if at > 0 {
                    text.push_str(", ");
                }
                marker(value, text, parameters);
            }
            text.push(')');
        }
    }
}
