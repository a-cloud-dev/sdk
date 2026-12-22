//! Records the fields of views and data structs, so that the page gets types.

use proc_macro2::TokenStream;
use quote::quote;
use serde_json::{Value, json};
use syn::{Attribute, Data, DeriveInput, Fields, GenericArgument, PathArguments, Type};

use crate::note;

const NUMBERS: [&str; 14] = [
    "u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize", "f32", "f64", "Id",
    "Version",
];
const TEXTS: [&str; 5] = ["String", "str", "char", "Uuid", "Timestamp"];
const LISTS: [&str; 4] = ["Vec", "VecDeque", "BTreeSet", "HashSet"];
const MAPS: [&str; 2] = ["BTreeMap", "HashMap"];
const WRAPPERS: [&str; 3] = ["Box", "Arc", "Rc"];

fn inner(arguments: &PathArguments) -> Vec<&Type> {
    let PathArguments::AngleBracketed(found) = arguments else {
        return Vec::new();
    };
    found
        .args
        .iter()
        .filter_map(|argument| match argument {
            GenericArgument::Type(kind) => Some(kind),
            _ => None,
        })
        .collect()
}

fn named(name: &str, arguments: &[&Type]) -> Value {
    let wrapped = |key: &str, at: usize| match arguments.get(at) {
        Some(kind) => json!({ key: described(kind) }),
        None => json!("unknown"),
    };
    match name {
        "bool" => json!("boolean"),
        "Option" => wrapped("optional", 0),
        "Value" => json!("unknown"),
        _ if NUMBERS.contains(&name) => json!("number"),
        _ if TEXTS.contains(&name) => json!("string"),
        _ if LISTS.contains(&name) => wrapped("list", 0),
        _ if MAPS.contains(&name) => wrapped("map", 1),
        _ if WRAPPERS.contains(&name) => arguments
            .first()
            .map_or(json!("unknown"), |kind| described(kind)),
        _ if arguments.is_empty() => json!({ "named": name }),
        _ => json!("unknown"),
    }
}

fn described(kind: &Type) -> Value {
    match kind {
        Type::Reference(reference) => described(&reference.elem),
        Type::Array(array) => json!({ "list": described(&array.elem) }),
        Type::Slice(slice) => json!({ "list": described(&slice.elem) }),
        Type::Path(path) => path.path.segments.last().map_or(json!("unknown"), |last| {
            named(&last.ident.to_string(), &inner(&last.arguments))
        }),
        _ => json!("unknown"),
    }
}

fn renamed(attributes: &[Attribute]) -> bool {
    attributes
        .iter()
        .any(|found| found.path().is_ident("serde"))
}

/// Nothing for a struct whose JSON this cannot know.
pub(crate) fn record(input: &DeriveInput, view: bool) -> Option<TokenStream> {
    let Data::Struct(data) = &input.data else {
        return None;
    };
    let Fields::Named(named) = &data.fields else {
        return None;
    };
    let adjusted = named.named.iter().any(|field| renamed(&field.attrs));
    if adjusted || renamed(&input.attrs) || !input.generics.params.is_empty() {
        return None;
    }
    let fields: Vec<Value> = named
        .named
        .iter()
        .filter_map(|field| {
            let name = field.ident.as_ref()?.to_string();
            let name = name.trim_start_matches("r#");
            Some(json!([name, described(&field.ty)]))
        })
        .collect();
    let fact = note::more(&json!({
        "kind": "shape",
        "name": input.ident.to_string(),
        "view": view,
        "fields": fields,
    }));
    Some(quote!(#fact))
}
