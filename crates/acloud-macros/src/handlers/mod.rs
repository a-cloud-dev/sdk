//! Modules and functions the server calls besides routes. Each one brings its own
//! export, so a plugin without it carries none of it.

mod events;
mod jobs;
mod pages;
mod search;
mod serve;
mod service;
mod shell;
mod tools;
mod webhooks;
mod wit;

use proc_macro2::TokenStream;
use syn::{Attribute, Error, Item, ItemFn, ItemMod, Result, parse_quote};

pub(crate) use events::expand as events;
pub(crate) use jobs::expand as jobs;
pub(crate) use pages::{Modules, expand as pages, view};
pub(crate) use search::expand as search_source;
pub(crate) use serve::expand as serve;
pub(crate) use service::expand as service;
pub(crate) use shell::expand as shell;
pub(crate) use tools::expand as tools;
pub(crate) use webhooks::expand as webhooks;

/// Takes the attribute named `name` off a function, if it has one.
fn take(function: &mut ItemFn, names: &[&str]) -> Option<Attribute> {
    let at = function.attrs.iter().position(|attribute| {
        let last = attribute.path().segments.last();
        last.is_some_and(|last| names.iter().any(|name| last.ident == name))
    })?;
    Some(function.attrs.remove(at))
}

/// The functions of a module that carry one of the attributes, without it.
fn marked(module: &mut ItemMod, names: &[&str]) -> Result<Vec<(Attribute, ItemFn)>> {
    let found = perhaps_marked(module, names)?;
    if found.is_empty() {
        return Err(unmarked(module, names));
    }
    Ok(found)
}

fn unmarked(module: &ItemMod, names: &[&str]) -> Error {
    let names: Vec<String> = names.iter().map(|name| format!("#[{name}]")).collect();
    let message = format!("mark at least one function with {}", names.join(" or "));
    Error::new(module.ident.span(), message)
}

/// The same, when a module may do without.
fn perhaps_marked(module: &mut ItemMod, names: &[&str]) -> Result<Vec<(Attribute, ItemFn)>> {
    let mut found = Vec::new();
    for item in items(module)? {
        if let Item::Fn(function) = item
            && let Some(attribute) = take(function, names)
        {
            found.push((attribute, function.clone()));
        }
    }
    Ok(found)
}

/// A module whose items can be changed.
fn items(module: &mut ItemMod) -> Result<&mut Vec<Item>> {
    let span = module.ident.span();
    let content = module.content.as_mut().map(|(_, items)| items);
    content.ok_or_else(|| Error::new(span, "write the module in place: mod name { ... }"))
}

/// Puts generated items into the module.
fn append(mut module: ItemMod, generated: TokenStream) -> Result<TokenStream> {
    let file: syn::File = syn::parse2(generated)?;
    if let Some((_, items)) = &mut module.content {
        items.extend(file.items);
    }
    module.attrs.push(parse_quote!(#[allow(dead_code)]));
    Ok(quote::quote!(#module))
}
