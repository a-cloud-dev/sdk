//! What `#[table(...)]` on the struct says: the name, and keys and indexes
//! over several columns.

use heck::ToSnakeCase;
use proc_macro2::Span;
use syn::meta::ParseNestedMeta;
use syn::{DeriveInput, Error, Ident, LitStr, Result};

use super::columns::{Column, check_name};

#[derive(Default)]
pub(super) struct Together {
    pub(super) unique: Vec<Vec<Ident>>,
    pub(super) index: Vec<Vec<Ident>>,
}

impl Together {
    pub(super) fn require_fields(&self, columns: &[Column<'_>]) -> Result<()> {
        for name in self.unique.iter().chain(&self.index).flatten() {
            if !columns.iter().any(|column| column.ident == name) {
                let message = format!("there is no field `{name}` in this table");
                return Err(Error::new(name.span(), message));
            }
        }
        Ok(())
    }
}

fn columns(meta: &ParseNestedMeta) -> Result<Vec<Ident>> {
    let mut found = Vec::new();
    meta.parse_nested_meta(|column| {
        found.push(column.path.require_ident()?.clone());
        Ok(())
    })?;
    if found.len() < 2 {
        let message = "name two or more columns; for one, mark the field instead";
        return Err(meta.error(message));
    }
    Ok(found)
}

/// The name of the table and what is declared over several columns.
pub(super) fn declared(input: &DeriveInput) -> Result<(String, Together)> {
    let mut name = input.ident.to_string().to_snake_case();
    let mut span: Span = input.ident.span();
    let mut together = Together::default();
    for attribute in &input.attrs {
        if !attribute.path().is_ident("table") {
            continue;
        }
        attribute.parse_nested_meta(|meta| {
            if meta.path.is_ident("name") {
                let written: LitStr = meta.value()?.parse()?;
                span = written.span();
                name = written.value();
            } else if meta.path.is_ident("unique") {
                together.unique.push(columns(&meta)?);
            } else if meta.path.is_ident("index") {
                together.index.push(columns(&meta)?);
            } else {
                return Err(meta.error("use name = \"...\", unique(a, b) or index(a, b)"));
            }
            Ok(())
        })?;
    }
    check_name(&name, span)?;
    Ok((name, together))
}

pub(crate) fn table_name(input: &DeriveInput) -> Result<String> {
    declared(input).map(|(name, _)| name)
}
