use heck::ToKebabCase;
use syn::Ident;

use super::model::{Api, Function, Shape};

pub(super) const INTERFACE: &str = "api";
pub(super) const WORLD: &str = "provider";

fn named(name: &Ident) -> String {
    format!("%{}", name.to_string().to_kebab_case())
}

fn type_of(shape: &Shape) -> String {
    match shape {
        Shape::Bool => "bool".to_owned(),
        Shape::Plain(name) => (*name).to_owned(),
        Shape::Id => "s64".to_owned(),
        Shape::List(item) => format!("list<{}>", type_of(item)),
        Shape::Optional(item) => format!("option<{}>", type_of(item)),
        Shape::Named(name) => named(name),
    }
}

fn typed(list: &[(Ident, Shape)]) -> String {
    let parts: Vec<String> = list
        .iter()
        .map(|(name, shape)| format!("{}: {}", named(name), type_of(shape)))
        .collect();
    parts.join(", ")
}

fn function(found: &Function) -> String {
    let ok = found
        .result
        .as_ref()
        .map_or_else(|| "_".to_owned(), type_of);
    format!(
        "  {}: func({}) -> result<{ok}, failure>;\n",
        named(&found.name),
        typed(&found.parameters)
    )
}

/// The description of the offered functions that other plugins build against.
pub(super) fn text(plugin: &str, version: &str, api: &Api) -> String {
    let mut out = format!("package plugin:{plugin}@{version};\n\ninterface {INTERFACE} {{\n");
    out.push_str(
        "  variant failure {\n    not-found,\n    denied,\n    invalid(string),\n    \
         conflict(string),\n    limit(string),\n    unavailable,\n  }\n",
    );
    for record in &api.records {
        let fields = typed(&record.fields);
        out.push_str(&format!(
            "  record {} {{ {fields} }}\n",
            named(&record.name)
        ));
    }
    for choice in &api.choices {
        let cases: Vec<String> = choice.cases.iter().map(named).collect();
        let cases = cases.join(", ");
        out.push_str(&format!("  enum {} {{ {cases} }}\n", named(&choice.name)));
    }
    for found in &api.functions {
        out.push_str(&function(found));
    }
    out.push_str(&format!(
        "}}\n\nworld {WORLD} {{\n  export {INTERFACE};\n}}\n"
    ));
    out
}
