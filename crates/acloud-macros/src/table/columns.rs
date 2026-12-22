use heck::ToSnakeCase;
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Error, Field, Fields, Ident, LitStr, Result, Type};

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
}

pub(super) struct Parsed<'a> {
    pub(super) name: String,
    pub(super) columns: Vec<Column<'a>>,
}

fn check_name(name: &str, span: proc_macro2::Span) -> Result<()> {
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
    };
    attributes(&mut column)?;
    Ok(column)
}

fn attributes(column: &mut Column<'_>) -> Result<()> {
    for attribute in &column.field.attrs {
        if attribute.path().is_ident("unique") {
            column.unique = true;
        } else if attribute.path().is_ident("index") {
            column.index = true;
        } else if attribute.path().is_ident("references") {
            let target: Ident = attribute.parse_args()?;
            column.references = Some(target.to_string().to_snake_case());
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

pub(crate) fn table_name(input: &DeriveInput) -> Result<String> {
    let mut name = input.ident.to_string().to_snake_case();
    let mut span = input.ident.span();
    for attribute in &input.attrs {
        if attribute.path().is_ident("table") {
            attribute.parse_nested_meta(|meta| {
                if !meta.path.is_ident("name") {
                    return Err(meta.error("only #[table(name = \"...\")] exists"));
                }
                let written: LitStr = meta.value()?.parse()?;
                span = written.span();
                name = written.value();
                Ok(())
            })?;
        }
    }
    check_name(&name, span)?;
    Ok(name)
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
    Ok(Parsed {
        name: table_name(input)?,
        columns,
    })
}
