//! An interface as named functions and types, so that a change can be named.

use std::collections::BTreeMap;

use semver::Version;
use wit_parser::{InterfaceId, Resolve, Type, TypeDefKind};

use crate::{Result, messages};

#[derive(Debug, PartialEq, Eq)]
pub struct Function {
    pub arguments: Vec<(String, String)>,
    pub result: String,
}

/// A record, enum or variant: its fields or cases in order, with their types.
#[derive(Debug, PartialEq, Eq)]
pub struct Named {
    pub what: &'static str,
    pub members: Vec<(String, String)>,
}

#[derive(Debug)]
pub struct Interface {
    pub version: Version,
    pub functions: BTreeMap<String, Function>,
    pub types: BTreeMap<String, Named>,
}

fn optional(resolve: &Resolve, ty: Option<Type>) -> String {
    ty.map_or_else(|| "nothing".to_owned(), |ty| render(resolve, ty))
}

/// Named records and choices are written by name, all else in full.
fn render(resolve: &Resolve, ty: Type) -> String {
    let Type::Id(id) = ty else {
        let plain = format!("{ty:?}").to_lowercase();
        return plain;
    };
    let found = &resolve.types[id];
    match &found.kind {
        TypeDefKind::Type(inner) => render(resolve, *inner),
        TypeDefKind::List(inner) => format!("list<{}>", render(resolve, *inner)),
        TypeDefKind::Option(inner) => format!("option<{}>", render(resolve, *inner)),
        TypeDefKind::Result(both) => format!(
            "result<{}, {}>",
            optional(resolve, both.ok),
            optional(resolve, both.err)
        ),
        TypeDefKind::Tuple(tuple) => {
            let parts: Vec<String> = tuple.types.iter().map(|t| render(resolve, *t)).collect();
            format!("({})", parts.join(", "))
        }
        other => found.name.clone().unwrap_or_else(|| format!("{other:?}")),
    }
}

fn named(resolve: &Resolve, kind: &TypeDefKind) -> Option<Named> {
    let (what, members) = match kind {
        TypeDefKind::Record(record) => (
            "field",
            record
                .fields
                .iter()
                .map(|f| (f.name.clone(), render(resolve, f.ty)))
                .collect(),
        ),
        TypeDefKind::Enum(choice) => (
            "case",
            choice
                .cases
                .iter()
                .map(|c| (c.name.clone(), String::new()))
                .collect(),
        ),
        TypeDefKind::Variant(variant) => (
            "case",
            variant
                .cases
                .iter()
                .map(|c| (c.name.clone(), optional(resolve, c.ty)))
                .collect(),
        ),
        _ => return None,
    };
    Some(Named { what, members })
}

fn read(resolve: &Resolve, interface: InterfaceId, version: Version) -> Interface {
    let found = &resolve.interfaces[interface];
    let functions = found.functions.values().map(|function| {
        let arguments = function
            .params
            .iter()
            .map(|p| (p.name.clone(), render(resolve, p.ty)))
            .collect();
        let result = optional(resolve, function.result);
        (function.name.clone(), Function { arguments, result })
    });
    let types = found.types.iter().filter_map(|(name, id)| {
        named(resolve, &resolve.types[*id].kind).map(|found| (name.clone(), found))
    });
    Interface {
        version,
        functions: functions.collect(),
        types: types.collect(),
    }
}

pub fn parse(text: &str) -> Result<Interface> {
    let mut resolve = Resolve::new();
    let package = resolve
        .push_str("api.wit", text)
        .map_err(messages::unreadable_build)?;
    let package = &resolve.packages[package];
    let version = package.name.version.clone();
    let interface = package.interfaces.get("api").copied();
    match (version, interface) {
        (Some(version), Some(interface)) => Ok(read(&resolve, interface, version)),
        _ => Err(messages::unreadable_build(
            "no offered functions were found",
        )),
    }
}
