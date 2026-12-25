use heck::ToKebabCase;
use syn::spanned::Spanned;
use syn::{
    Error, Fields, FnArg, Ident, Item, ItemEnum, ItemFn, ItemMod, ItemStruct, Pat, Result,
    ReturnType, Type, Visibility,
};

use crate::types;

pub(super) enum Shape {
    Bool,
    Plain(&'static str),
    Id,
    List(Box<Shape>),
    Optional(Box<Shape>),
    Named(Ident),
}

pub(super) struct Record {
    pub(super) name: Ident,
    pub(super) fields: Vec<(Ident, Shape)>,
}

pub(super) struct Choice {
    pub(super) name: Ident,
    pub(super) cases: Vec<Ident>,
}

pub(super) struct Function {
    pub(super) name: Ident,
    pub(super) parameters: Vec<(Ident, Shape)>,
    pub(super) result: Option<Shape>,
}

#[derive(Default)]
pub(super) struct Api {
    pub(super) records: Vec<Record>,
    pub(super) choices: Vec<Choice>,
    pub(super) functions: Vec<Function>,
}

const RESERVED: [(&str, &str); 2] = [
    ("Failure", "it is how errors reach other plugins"),
    ("Guest", "the server's bindings need it"),
];

fn check_name(name: &Ident) -> Result<()> {
    let kebab = name.to_string().to_kebab_case();
    let is_fine = kebab
        .split('-')
        .all(|word| word.starts_with(|c: char| c.is_ascii_alphabetic()));
    if let Some((taken, why)) = RESERVED.iter().find(|(taken, _)| name == taken) {
        let message = format!("the name `{taken}` is taken: {why}; call yours something else");
        return Err(Error::new(name.span(), message));
    }
    if !is_fine {
        let message =
            format!("`{name}` cannot be offered to other plugins; start each word with a letter");
        return Err(Error::new(name.span(), message));
    }
    Ok(())
}

fn plain(name: &str) -> Option<&'static str> {
    Some(match name {
        "u8" => "u8",
        "i32" => "s32",
        "u32" => "u32",
        "i64" => "s64",
        "u64" => "u64",
        "f64" => "f64",
        "String" => "string",
        _ => return None,
    })
}

fn shape(ty: &Type, known: &[Ident]) -> Result<Shape> {
    let refused = || {
        Error::new(
            ty.span(),
            "other plugins cannot receive this type; use bool, u8, i32, i64, u32, u64, \
             f64, String, Id, Vec, Option, or a struct or enum declared in this module",
        )
    };
    let name = types::name(ty).ok_or_else(refused)?;
    let arguments = types::arguments(ty);
    Ok(match (name.as_str(), arguments.as_slice()) {
        ("bool", []) => Shape::Bool,
        ("Id", []) => Shape::Id,
        ("Vec", [item]) => Shape::List(Box::new(shape(item, known)?)),
        ("Option", [item]) => Shape::Optional(Box::new(shape(item, known)?)),
        (other, []) => match plain(other) {
            Some(found) => Shape::Plain(found),
            None => Shape::Named(
                known
                    .iter()
                    .find(|ident| *ident == other)
                    .cloned()
                    .ok_or_else(refused)?,
            ),
        },
        _ => return Err(refused()),
    })
}

fn record(item: &ItemStruct, known: &[Ident]) -> Result<Record> {
    let Fields::Named(fields) = &item.fields else {
        return Err(Error::new(item.span(), "give the fields names"));
    };
    check_name(&item.ident)?;
    let fields = fields
        .named
        .iter()
        .filter_map(|field| Some((field.ident.clone()?, field)))
        .map(|(ident, field)| {
            check_name(&ident)?;
            if !matches!(field.vis, Visibility::Public(_)) {
                return Err(Error::new(ident.span(), "make this field pub"));
            }
            Ok((ident, shape(&field.ty, known)?))
        })
        .collect::<Result<_>>()?;
    Ok(Record {
        name: item.ident.clone(),
        fields,
    })
}

fn choice(item: &ItemEnum) -> Result<Choice> {
    check_name(&item.ident)?;
    let cases = item
        .variants
        .iter()
        .map(|variant| {
            check_name(&variant.ident)?;
            if !matches!(variant.fields, Fields::Unit) {
                let message = "a choice offered to other plugins has no data";
                return Err(Error::new(variant.span(), message));
            }
            Ok(variant.ident.clone())
        })
        .collect::<Result<_>>()?;
    Ok(Choice {
        name: item.ident.clone(),
        cases,
    })
}

fn result_of(item: &ItemFn, known: &[Ident]) -> Result<Option<Shape>> {
    let message = "a function offered to other plugins returns Result<T> or Result<()>";
    let ReturnType::Type(_, ty) = &item.sig.output else {
        return Err(Error::new(item.sig.ident.span(), message));
    };
    let arguments = types::arguments(ty);
    let (Some("Result"), [value]) = (types::name(ty).as_deref(), arguments.as_slice()) else {
        return Err(Error::new(ty.span(), message));
    };
    match value {
        Type::Tuple(tuple) if tuple.elems.is_empty() => Ok(None),
        other => shape(other, known).map(Some),
    }
}

fn function(item: &ItemFn, known: &[Ident]) -> Result<Function> {
    check_name(&item.sig.ident)?;
    if item.sig.asyncness.is_some() || !item.sig.generics.params.is_empty() {
        let message = "a function offered to other plugins is neither async nor generic";
        return Err(Error::new(item.sig.ident.span(), message));
    }
    let parameters = item
        .sig
        .inputs
        .iter()
        .map(|argument| {
            let message = "give this argument a name and an owned type";
            let FnArg::Typed(typed) = argument else {
                return Err(Error::new(argument.span(), message));
            };
            let Pat::Ident(pattern) = typed.pat.as_ref() else {
                return Err(Error::new(typed.pat.span(), message));
            };
            check_name(&pattern.ident)?;
            Ok((pattern.ident.clone(), shape(&typed.ty, known)?))
        })
        .collect::<Result<_>>()?;
    Ok(Function {
        name: item.sig.ident.clone(),
        parameters,
        result: result_of(item, known)?,
    })
}

/// Other plugins see types and functions under one kind of name.
fn require_distinct(api: &Api) -> Result<()> {
    let records = api.records.iter().map(|found| &found.name);
    let choices = api.choices.iter().map(|found| &found.name);
    let functions = api.functions.iter().map(|found| &found.name);
    let mut seen = vec!["failure".to_owned()];
    for name in records.chain(choices).chain(functions) {
        let kebab = name.to_string().to_kebab_case();
        if seen.contains(&kebab) {
            let message = format!(
                "two things here are called `{kebab}` for other plugins; rename one, \
                 for example a function to `get_{}`",
                kebab.replace('-', "_")
            );
            return Err(Error::new(name.span(), message));
        }
        seen.push(kebab);
    }
    Ok(())
}

fn is_public(visibility: &Visibility) -> bool {
    matches!(visibility, Visibility::Public(_))
}

pub(super) fn read(module: &ItemMod) -> Result<Api> {
    let message = "write the module in place: pub mod api { ... }";
    let Some((_, items)) = &module.content else {
        return Err(Error::new(module.ident.span(), message));
    };
    let known: Vec<Ident> = items
        .iter()
        .filter_map(|item| match item {
            Item::Struct(found) if is_public(&found.vis) => Some(found.ident.clone()),
            Item::Enum(found) if is_public(&found.vis) => Some(found.ident.clone()),
            _ => None,
        })
        .collect();
    let mut api = Api::default();
    for item in items {
        match item {
            Item::Struct(found) if is_public(&found.vis) => {
                api.records.push(record(found, &known)?);
            }
            Item::Enum(found) if is_public(&found.vis) => api.choices.push(choice(found)?),
            Item::Fn(found) if is_public(&found.vis) => {
                api.functions.push(function(found, &known)?);
            }
            _ => {}
        }
    }
    require_distinct(&api)?;
    if api.functions.is_empty() {
        let message = "add at least one `pub fn` for other plugins to call";
        return Err(Error::new(module.ident.span(), message));
    }
    Ok(api)
}
