use std::path::Path;

use acloud_peers::{Offer, client};
use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Ident, Token};

pub(crate) struct Arguments {
    plugin: Ident,
    is_optional: bool,
}

impl Parse for Arguments {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let plugin: Ident = input.parse()?;
        let mut is_optional = false;
        if input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let word: Ident = input.parse()?;
            if word != "optional" {
                return Err(syn::Error::new(
                    word.span(),
                    "after the name of the plugin only `optional` can stand",
                ));
            }
            is_optional = true;
        }
        Ok(Self {
            plugin,
            is_optional,
        })
    }
}

/// A description in `deps/`, and the line that makes a change to it rebuild.
fn pinned(at: &Ident, file: &str) -> syn::Result<Option<(String, TokenStream)>> {
    let folder = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let path = Path::new(&folder).join("deps").join(file);
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path)
        .map_err(|error| syn::Error::new(at.span(), format!("deps/{file}: {error}")))?;
    let below = format!("/deps/{file}");
    let watched = quote! {
        const _: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), #below));
    };
    Ok(Some((text, watched)))
}

pub(crate) fn expand(arguments: &Arguments) -> syn::Result<TokenStream> {
    let module = &arguments.plugin;
    let plugin = module.to_string().replace('_', "-");
    let wit = pinned(module, &format!("{plugin}.wit"))?;
    let events = pinned(module, &format!("{plugin}.events.toml"))?;
    let made = client(&Offer {
        plugin: &plugin,
        wit: wit.as_ref().map(|(text, _)| text.as_str()),
        events: events.as_ref().map(|(text, _)| text.as_str()),
        is_optional: arguments.is_optional,
    })
    .map_err(|fault| syn::Error::new(module.span(), fault))?;
    let items: TokenStream = made
        .code
        .parse()
        .map_err(|error| syn::Error::new(module.span(), format!("deps/{plugin}.wit: {error}")))?;
    let watched = [wit, events].into_iter().flatten().map(|(_, line)| line);
    Ok(quote! {
        #[allow(dead_code)]
        pub mod #module {
            #(#watched)*
            #items
        }
    })
}
