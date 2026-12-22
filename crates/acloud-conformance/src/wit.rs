//! Compares the platform interfaces the SDK was written against with those of a
//! platform checkout, by meaning: comments, layout and order do not count.

use std::collections::BTreeMap;
use std::path::Path;

use wit_parser::{Function, Handle, PackageId, Resolve, Type, TypeDefKind};

type Items = BTreeMap<String, String>;
type Packages = BTreeMap<String, String>;

fn render(resolve: &Resolve, ty: Type) -> String {
    let Type::Id(id) = ty else {
        return format!("{ty:?}").to_lowercase();
    };
    let found = &resolve.types[id];
    match &found.name {
        Some(name) => name.clone(),
        None => shape(resolve, &found.kind),
    }
}

fn optional(resolve: &Resolve, ty: Option<Type>) -> String {
    ty.map_or_else(|| "_".to_owned(), |ty| render(resolve, ty))
}

fn joined(parts: impl Iterator<Item = String>) -> String {
    parts.collect::<Vec<_>>().join(", ")
}

fn shape(resolve: &Resolve, kind: &TypeDefKind) -> String {
    match kind {
        TypeDefKind::Type(inner) => render(resolve, *inner),
        TypeDefKind::List(inner) => format!("list<{}>", render(resolve, *inner)),
        TypeDefKind::Option(inner) => format!("option<{}>", render(resolve, *inner)),
        TypeDefKind::Result(found) => format!(
            "result<{}, {}>",
            optional(resolve, found.ok),
            optional(resolve, found.err)
        ),
        TypeDefKind::Tuple(found) => {
            let types = found.types.iter().map(|ty| render(resolve, *ty));
            format!("tuple<{}>", joined(types))
        }
        TypeDefKind::Record(found) => {
            let fields = found.fields.iter();
            let fields = fields.map(|f| format!("{}: {}", f.name, render(resolve, f.ty)));
            format!("record {{ {} }}", joined(fields))
        }
        TypeDefKind::Variant(found) => {
            let cases = found.cases.iter();
            let cases = cases.map(|c| format!("{}({})", c.name, optional(resolve, c.ty)));
            format!("variant {{ {} }}", joined(cases))
        }
        TypeDefKind::Enum(found) => {
            let cases = found.cases.iter().map(|case| case.name.clone());
            format!("enum {{ {} }}", joined(cases))
        }
        TypeDefKind::Handle(Handle::Own(id)) => {
            format!("own<{}>", render(resolve, Type::Id(*id)))
        }
        TypeDefKind::Handle(Handle::Borrow(id)) => {
            format!("borrow<{}>", render(resolve, Type::Id(*id)))
        }
        other => format!("{other:?}"),
    }
}

fn signature(resolve: &Resolve, function: &Function) -> String {
    let parameters = function
        .params
        .iter()
        .map(|p| format!("{}: {}", p.name, render(resolve, p.ty)));
    let result = optional(resolve, function.result);
    format!("func({}) -> {result}", joined(parameters))
}

/// The files of a folder and of the folders in it, gathered by package.
fn packages(folder: &Path, found: &mut Packages) -> std::io::Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            packages(&path, found)?;
        } else if path.extension().is_some_and(|extension| extension == "wit") {
            let text = std::fs::read_to_string(&path)?;
            let Some((header, body)) = text.split_once(';') else {
                continue;
            };
            let name = header.lines().last().unwrap_or_default();
            let name = name.trim_start_matches("package").trim();
            found.entry(name.to_owned()).or_default().push_str(body);
        }
    }
    Ok(())
}

/// Every type and function, by package. Packages may use `acloud:platform`, so
/// it is read first.
fn interfaces(packages: &Packages) -> Result<BTreeMap<String, Items>, String> {
    let mut resolve = Resolve::default();
    let mut order: Vec<&String> = packages.keys().collect();
    order.sort_by_key(|name| !name.starts_with("acloud:platform@"));
    let mut found = BTreeMap::new();
    for package in order {
        let text = format!("package {package};\n{}", packages[package]);
        let id = resolve
            .push_str("package.wit", &text)
            .map_err(|error| format!("{package}: {error:#}"))?;
        found.insert(package.clone(), items(&resolve, id, package));
    }
    Ok(found)
}

fn items(resolve: &Resolve, package: PackageId, name: &str) -> Items {
    let short = name.split(['@', ':']).nth(1).unwrap_or(name);
    let prefix = match short {
        "platform" => String::new(),
        other => format!("{other}:"),
    };
    let mut found = Items::new();
    for (_, interface) in resolve.interfaces.iter() {
        if interface.package != Some(package) {
            continue;
        }
        let name = interface.name.clone().unwrap_or_default();
        for (item, id) in &interface.types {
            let text = shape(resolve, &resolve.types[*id].kind);
            found.insert(format!("{prefix}{name}.{item}"), text);
        }
        for (item, function) in &interface.functions {
            let text = signature(resolve, function);
            found.insert(format!("{prefix}{name}.{item}"), text);
        }
    }
    found
}

fn read(folder: &Path) -> Result<Packages, String> {
    let mut found = Packages::new();
    packages(folder, &mut found).map_err(|error| format!("{}: {error}", folder.display()))?;
    Ok(found)
}

/// One line for each difference, none if the two agree. A package of the SDK
/// that the platform folder does not have at all is named once.
pub fn differences(sdk: &Path, platform: &Path) -> Result<Vec<String>, String> {
    let (mut ours, theirs) = (read(sdk)?, read(platform)?);
    let mut found = Vec::new();
    ours.retain(|package, _| {
        let known = theirs.contains_key(package);
        if !known {
            found.push(format!("package {package} is not in the platform"));
        }
        known
    });
    let mut own: Items = interfaces(&ours)?.into_values().flatten().collect();
    for (name, shape) in interfaces(&theirs)?.into_values().flatten() {
        match own.remove(&name) {
            None => found.push(format!("{name} is missing in the SDK: {shape}")),
            Some(known) if known != shape => {
                found.push(format!("{name} differs: SDK {known}, platform {shape}"));
            }
            Some(_) => {}
        }
    }
    let extra = own.keys();
    found.extend(extra.map(|name| format!("{name} is not in the platform")));
    Ok(found)
}
