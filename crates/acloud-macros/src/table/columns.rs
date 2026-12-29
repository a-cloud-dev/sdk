use heck::ToSnakeCase;
use syn::parse::ParseStream;
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Error, Field, Fields, Ident, Result, Token, Type};

use super::declared::{Together, declared};
use crate::types;

const REFUSED_PREFIXES: [&str; 3] = ["pg_", "acloud", "_acloud"];
const REFUSED_NAMES: [&str; 12] = [
    "information_schema",
    "regclass",
    "regcollation",
    "regconfig",
    "regdictionary",
    "regnamespace",
    "regoper",
    "regoperator",
    "regproc",
    "regprocedure",
    "regrole",
    "regtype",
];
const MAX_NAME: usize = 40;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Role {
    Key,
    Version,
    Data,
}

pub(super) struct Column<'a> {
    pub(super) field: &'a Field,
    pub(super) ident: &'a Ident,
    pub(super) name: String,
    pub(super) kind: &'static str,
    pub(super) nullable: bool,
    pub(super) role: Role,
    pub(super) unique: bool,
    pub(super) index: bool,
    pub(super) references: Option<String>,
    pub(super) on_delete: Option<&'static str>,
    pub(super) person: Option<&'static str>,
}

pub(super) struct Parsed<'a> {
    pub(super) name: String,
    pub(super) columns: Vec<Column<'a>>,
    pub(super) together: Together,
}

pub(super) fn check_name(name: &str, span: proc_macro2::Span) -> Result<()> {
    let is_plain = name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    if !is_plain || name.len() > MAX_NAME {
        let message = format!(
            "`{name}` cannot be stored: use a-z, 0-9 and _, start with a letter, \
             at most {MAX_NAME} characters"
        );
        return Err(Error::new(span, message));
    }
    let is_reserved = REFUSED_NAMES.contains(&name)
        || REFUSED_PREFIXES
            .iter()
            .any(|prefix| name.starts_with(prefix));
    if is_reserved {
        let message = format!("`{name}` is a reserved name, choose another one");
        return Err(Error::new(span, message));
    }
    Ok(())
}

fn kind(ty: &Type) -> Result<(&'static str, bool)> {
    let inner = types::optional(ty);
    let nullable = inner.is_some();
    let ty = inner.unwrap_or(ty);
    let kind = match types::name(ty).as_deref() {
        Some("bool") => "bool",
        Some("i32") => "i32",
        Some("i64" | "Id") => "i64",
        Some("f64") => "f64",
        Some("String") => "text",
        Some("Timestamp") => "timestamp",
        Some("Uuid") => "uuid",
        Some("Json") => "json",
        Some("Version") if !nullable => "version",
        Some("Vec")
            if types::arguments(ty)
                .first()
                .is_some_and(|item| types::name(item).as_deref() == Some("u8")) =>
        {
            "bytes"
        }
        _ => {
            let message = "this type cannot be a column; use bool, i32, i64, f64, String, \
                           Vec<u8>, Timestamp, Uuid, Json<T>, Id, Version, or Option of these";
            return Err(Error::new(ty.span(), message));
        }
    };
    Ok((kind, nullable))
}

fn column(field: &Field) -> Result<Column<'_>> {
    let ident = field
        .ident
        .as_ref()
        .ok_or_else(|| Error::new(field.span(), "a table needs named fields"))?;
    let name = ident.to_string();
    check_name(&name, ident.span())?;
    if name == "tenant" {
        let message = "`tenant` is added for you, remove this field";
        return Err(Error::new(ident.span(), message));
    }
    let (kind, nullable) = kind(&field.ty)?;
    let role = match (name.as_str(), kind) {
        ("id", _) => Role::Key,
        (_, "version") => Role::Version,
        _ => Role::Data,
    };
    let is_id = types::name(&field.ty).as_deref() == Some("Id");
    if role == Role::Key && !is_id {
        let message = "the key is written `id: Id`";
        return Err(Error::new(field.ty.span(), message));
    }
    let mut column = Column {
        field,
        ident,
        name,
        kind,
        nullable,
        role,
        unique: false,
        index: false,
        references: None,
        on_delete: None,
        person: None,
    };
    attributes(&mut column)?;
    Ok(column)
}

/// `Project` or `Project, on_delete = cascade`.
fn reference(input: ParseStream) -> Result<(String, Option<&'static str>)> {
    let target: Ident = input.parse()?;
    let target = target.to_string().to_snake_case();
    if input.is_empty() {
        return Ok((target, None));
    }
    input.parse::<Token![,]>()?;
    let name: Ident = input.parse()?;
    input.parse::<Token![=]>()?;
    let action: Ident = input.parse()?;
    if name != "on_delete" {
        return Err(Error::new(name.span(), "only `on_delete = ...` exists"));
    }
    match action.to_string().as_str() {
        "cascade" => Ok((target, Some("cascade"))),
        "restrict" => Ok((target, None)),
        _ => {
            let message = "use `cascade` (the rows go too) or `restrict` (the other row \
                           stays while rows refer to it). The server cannot empty a \
                           reference yet: do that in your code before deleting";
            Err(Error::new(action.span(), message))
        }
    }
}

/// What becomes of a row when the person in this column is gone for good.
fn person(input: ParseStream) -> Result<&'static str> {
    let written: Ident = input.parse()?;
    match written.to_string().as_str() {
        "goes" => Ok("goes"),
        "stays" => Ok("stays"),
        _ => {
            let message = "use `goes` (the row goes with the person) or `stays`";
            Err(Error::new(written.span(), message))
        }
    }
}

fn attributes(column: &mut Column<'_>) -> Result<()> {
    for attribute in &column.field.attrs {
        if attribute.path().is_ident("unique") {
            column.unique = true;
        } else if attribute.path().is_ident("index") {
            column.index = true;
        } else if attribute.path().is_ident("references") {
            let (target, on_delete) = attribute.parse_args_with(reference)?;
            column.references = Some(target);
            column.on_delete = on_delete;
        } else if attribute.path().is_ident("person") {
            column.person = Some(attribute.parse_args_with(person)?);
        } else {
            continue;
        }
        if column.role != Role::Data {
            let message = "`id` and versions need no such mark";
            return Err(Error::new(attribute.span(), message));
        }
    }
    Ok(())
}

pub(super) fn read(input: &DeriveInput) -> Result<Parsed<'_>> {
    let message = "Table goes on a struct with named fields";
    let Data::Struct(data) = &input.data else {
        return Err(Error::new(input.ident.span(), message));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(Error::new(input.ident.span(), message));
    };
    if !input.generics.params.is_empty() {
        return Err(Error::new(
            input.generics.span(),
            "a table cannot be generic",
        ));
    }
    let columns = fields
        .named
        .iter()
        .map(column)
        .collect::<Result<Vec<_>>>()?;
    if !columns.iter().any(|column| column.role == Role::Key) {
        let message = "a table needs a field `id: Id`";
        return Err(Error::new(input.ident.span(), message));
    }
    if columns.iter().filter(|c| c.role == Role::Version).count() > 1 {
        let message = "a table has at most one field of type Version";
        return Err(Error::new(input.ident.span(), message));
    }
    let (name, together) = declared(input)?;
    together.require_fields(&columns)?;
    Ok(Parsed {
        name,
        columns,
        together,
    })
}
