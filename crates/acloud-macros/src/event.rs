//! `#[event("A work item changed.")] pub const ITEM_CHANGED: Event<Item>;`

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Error, Expr, ExprLit, Ident, Lit, Meta, Result, Token, Type, Visibility};

use crate::note;

pub(crate) struct Declared {
    attributes: Vec<Attribute>,
    visibility: Visibility,
    name: Ident,
    kind: Type,
}

impl Parse for Declared {
    fn parse(input: ParseStream) -> Result<Self> {
        let attributes = input.call(Attribute::parse_outer)?;
        let visibility = input.parse()?;
        input.parse::<Token![const]>()?;
        let name = input.parse()?;
        input.parse::<Token![:]>()?;
        let kind = input.parse()?;
        if input.peek(Token![=]) {
            return Err(input.error("leave out the value: #[event] gives the constant its value"));
        }
        input.parse::<Token![;]>()?;
        Ok(Self {
            attributes,
            visibility,
            name,
            kind,
        })
    }
}

fn line(attribute: &Attribute) -> Option<String> {
    let Meta::NameValue(found) = &attribute.meta else {
        return None;
    };
    match &found.value {
        Expr::Lit(ExprLit {
            lit: Lit::Str(text),
            ..
        }) if found.path.is_ident("doc") => Some(text.value()),
        _ => None,
    }
}

fn sentence(said: Option<String>, declared: &Declared) -> Result<String> {
    let lines = said.map_or_else(
        || declared.attributes.iter().filter_map(line).collect(),
        |said| vec![said],
    );
    let words: Vec<&str> = lines.iter().flat_map(|l| l.split_whitespace()).collect();
    if words.is_empty() {
        let message = "say in one sentence what happened: \
                       #[event(\"A work item was created or changed.\")]";
        return Err(Error::new(declared.name.span(), message));
    }
    Ok(words.join(" "))
}

fn event_name(name: &Ident) -> Result<String> {
    let text = name.to_string();
    let is_constant = text.starts_with(|c: char| c.is_ascii_uppercase())
        && text
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
    if !is_constant || text.len() > 64 {
        let message = "name the event like a constant: ITEM_CHANGED";
        return Err(Error::new(name.span(), message));
    }
    Ok(text.to_ascii_lowercase().replace('_', "-"))
}

pub(crate) fn expand(said: Option<String>, declared: &Declared) -> Result<TokenStream> {
    let text = serde_json::json!(sentence(said, declared)?);
    let name = event_name(&declared.name)?;
    let Declared {
        attributes,
        visibility,
        name: constant,
        kind,
    } = declared;
    let start = format!(
        r#"{}{{"kind":"event","name":"{name}","text":{text},"subject":""#,
        note::start()
    );
    let end = format!(r#""}}{}"#, note::end());
    let fact = note::joined(&[quote!(#start), quote!(#constant.kind()), quote!(#end)]);
    Ok(quote! {
        #(#attributes)*
        #visibility const #constant: #kind =
            <#kind>::declared(env!("CARGO_PKG_NAME"), #name);

        #[cfg(not(target_family = "wasm"))]
        ::acloud::__private::inventory::submit! {
            ::acloud::__private::DeclaredEvent(#name)
        }

        #fact
    })
}
