use std::collections::BTreeMap;

use wit_parser::{Resolve, Type, TypeDefKind};

use crate::{Result, messages};

type Signatures = BTreeMap<String, String>;

fn render_all(resolve: &Resolve, types: impl Iterator<Item = Type>) -> String {
    let parts: Vec<String> = types.map(|ty| render(resolve, ty)).collect();
    parts.join(", ")
}

fn optional(resolve: &Resolve, ty: Option<Type>) -> String {
    ty.map_or_else(|| "_".to_owned(), |ty| render(resolve, ty))
}

/// Writes a type out completely, so that equal texts mean equal shapes.
fn render(resolve: &Resolve, ty: Type) -> String {
    let Type::Id(id) = ty else {
        return format!("{ty:?}");
    };
    match &resolve.types[id].kind {
        TypeDefKind::Type(inner) => render(resolve, *inner),
        TypeDefKind::List(inner) => format!("list<{}>", render(resolve, *inner)),
        TypeDefKind::Option(inner) => format!("option<{}>", render(resolve, *inner)),
        TypeDefKind::Result(found) => format!(
            "result<{}, {}>",
            optional(resolve, found.ok),
            optional(resolve, found.err)
        ),
        TypeDefKind::Tuple(found) => {
            format!("({})", render_all(resolve, found.types.iter().copied()))
        }
        TypeDefKind::Record(found) => {
            let fields: Vec<String> = found
                .fields
                .iter()
                .map(|f| format!("{}: {}", f.name, render(resolve, f.ty)))
                .collect();
            format!("{{{}}}", fields.join(", "))
        }
        TypeDefKind::Enum(found) => {
            let cases: Vec<&str> = found.cases.iter().map(|c| c.name.as_str()).collect();
            format!("enum[{}]", cases.join(", "))
        }
        TypeDefKind::Variant(found) => {
            let cases: Vec<String> = found
                .cases
                .iter()
                .map(|c| format!("{}({})", c.name, optional(resolve, c.ty)))
                .collect();
            format!("variant[{}]", cases.join(", "))
        }
        other => format!("{other:?}"),
    }
}

fn signatures(text: &str) -> Result<(Signatures, [u64; 3])> {
    let mut resolve = Resolve::new();
    let package = resolve
        .push_str("api.wit", text)
        .map_err(messages::unreadable_build)?;
    let package = &resolve.packages[package];
    let version = package
        .name
        .version
        .as_ref()
        .map(|v| [v.major, v.minor, v.patch])
        .ok_or_else(|| messages::unreadable_build("no version"))?;
    let found = package
        .interfaces
        .values()
        .flat_map(|id| resolve.interfaces[*id].functions.values())
        .map(|function| {
            let parameters: Vec<String> = function
                .params
                .iter()
                .map(|p| format!("{}: {}", p.name, render(&resolve, p.ty)))
                .collect();
            let result = optional(&resolve, function.result);
            let signature = format!("({}) -> {result}", parameters.join(", "));
            (function.name.clone(), signature)
        })
        .collect();
    Ok((found, version))
}

fn written(version: [u64; 3]) -> String {
    format!("{}.{}.{}", version[0], version[1], version[2])
}

/// Fails if `current` would break callers built against `released`.
pub fn check(released: &str, current: &str) -> Result<()> {
    let (old, before) = signatures(released)?;
    let (new, after) = signatures(current)?;
    if after < before {
        return Err(messages::version_went_back(
            &written(before),
            &written(after),
        ));
    }
    let broken: Vec<String> = old
        .iter()
        .filter_map(|(name, signature)| match new.get(name) {
            None => Some(format!("{name} was removed")),
            Some(found) if found != signature => Some(format!("{name} changed its shape")),
            Some(_) => None,
        })
        .collect();
    if !broken.is_empty() && after[0] == before[0] {
        return Err(messages::breaking_change(&broken, before[0]));
    }
    let added: Vec<String> = new
        .keys()
        .filter(|name| !old.contains_key(*name))
        .map(|name| format!("{name} was added"))
        .collect();
    if !added.is_empty() && after[0] == before[0] && after[1] == before[1] {
        let next = written([before[0], before[1] + 1, 0]);
        return Err(messages::version_not_raised(&added, &next));
    }
    Ok(())
}
