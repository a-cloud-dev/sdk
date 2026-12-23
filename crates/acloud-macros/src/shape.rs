//! Records the fields of views and data structs, so that the page gets types.

use proc_macro2::TokenStream;
use quote::quote;
use serde_json::{Value, json};
use syn::{
    Attribute, Data, DataEnum, DataStruct, DeriveInput, Fields, GenericArgument, LitStr,
    PathArguments, Type,
};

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

/// The `rename_all` of these attributes. Nothing if one changes the JSON in a
/// way this does not follow.
fn casing(attributes: &[Attribute]) -> Option<Option<String>> {
    let mut casing = None;
    let serde = attributes
        .iter()
        .filter(|found| found.path().is_ident("serde"));
    for attribute in serde {
        let read = attribute.parse_nested_meta(|meta| {
            let value = match meta.value() {
                Ok(value) => Some(value.parse::<LitStr>()?.value()),
                Err(_) => None,
            };
            if meta.path.is_ident("rename_all") {
                casing = value;
            } else if !meta.path.is_ident("default") && !meta.path.is_ident("deny_unknown_fields") {
                return Err(meta.error("changes the JSON"));
            }
            Ok(())
        });
        read.ok()?;
    }
    Some(casing)
}

/// A variant as serde writes it.
fn cased(name: &str, casing: Option<&str>) -> Option<String> {
    let mut snake = String::new();
    for (at, letter) in name.char_indices() {
        if at > 0 && letter.is_uppercase() {
            snake.push('_');
        }
        snake.extend(letter.to_lowercase());
    }
    let mut camel = name.to_owned();
    if let Some(first) = camel.get_mut(..1) {
        first.make_ascii_lowercase();
    }
    Some(match casing {
        None | Some("PascalCase") => name.to_owned(),
        Some("lowercase") => name.to_lowercase(),
        Some("UPPERCASE") => name.to_uppercase(),
        Some("camelCase") => camel,
        Some("snake_case") => snake,
        Some("SCREAMING_SNAKE_CASE") => snake.to_uppercase(),
        Some("kebab-case") => snake.replace('_', "-"),
        _ => return None,
    })
}

/// The values of an enum whose variants carry nothing.
fn choices(data: &DataEnum, casing: Option<&str>) -> Option<Vec<String>> {
    data.variants
        .iter()
        .map(|variant| {
            let is_plain = matches!(variant.fields, Fields::Unit)
                && !variant.attrs.iter().any(|a| a.path().is_ident("serde"));
            let name = variant.ident.to_string();
            is_plain.then(|| cased(&name, casing)).flatten()
        })
        .collect()
}

fn fields(data: &DataStruct) -> Option<Vec<Value>> {
    let Fields::Named(named) = &data.fields else {
        return None;
    };
    named
        .named
        .iter()
        .map(|field| {
            let name = field.ident.as_ref()?.to_string();
            let name = name.trim_start_matches("r#");
            casing(&field.attrs)?
                .is_none()
                .then(|| json!([name, described(&field.ty)]))
        })
        .collect()
}

fn fact(input: &DeriveInput, view: bool) -> Option<Value> {
    if !input.generics.params.is_empty() {
        return None;
    }
    let casing = casing(&input.attrs)?;
    let (fields, choices) = match &input.data {
        Data::Struct(data) if casing.is_none() => (fields(data)?, Vec::new()),
        Data::Enum(data) => (Vec::new(), choices(data, casing.as_deref())?),
        _ => return None,
    };
    Some(json!({
        "kind": "shape",
        "name": input.ident.to_string(),
        "view": view,
        "fields": fields,
        "choices": choices,
    }))
}

/// Nothing for a type whose JSON this cannot know.
pub(crate) fn record(input: &DeriveInput, view: bool) -> Option<TokenStream> {
    let fact = note::more(&fact(input, view)?);
    Some(quote!(#fact))
}

#[cfg(test)]
mod tests {
    use syn::parse_quote;

    use super::*;

    fn told(input: DeriveInput) -> Value {
        fact(&input, false).unwrap_or(Value::Null)
    }

    #[test]
    fn a_default_does_not_hide_a_struct() {
        let shape = told(parse_quote! {
            #[serde(default, deny_unknown_fields)]
            struct Input {
                #[serde(default)]
                title: String,
                #[serde(default = "one")]
                count: u32,
            }
        });
        let fields = json!([["title", "string"], ["count", "number"]]);
        assert_eq!(shape["fields"], fields);
    }

    #[test]
    fn an_enum_without_fields_is_its_values() {
        let shape = told(parse_quote! {
            #[serde(rename_all = "snake_case")]
            enum Kind { Inbox, SentItems }
        });
        assert_eq!(shape["choices"], json!(["inbox", "sent_items"]));
    }

    #[test]
    fn what_changes_the_json_otherwise_stays_unknown() {
        let renamed = told(parse_quote! {
            struct Input { #[serde(rename = "name")] title: String }
        });
        let carrying = told(parse_quote! {
            enum Act { Move(String) }
        });
        assert_eq!([renamed, carrying], [Value::Null, Value::Null]);
    }
}
