use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{DeriveInput, Error, Ident, LitStr, Result, Token, parenthesized};

use crate::{note, table};

const LIVE: &str = "say who may do what in the live room: live(read = \"view\", write = \"edit\")";

pub(crate) struct Arguments {
    actions: Vec<LitStr>,
    live: Option<(LitStr, LitStr)>,
}

impl Parse for Arguments {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut found = Self {
            actions: Vec::new(),
            live: None,
        };
        while !input.is_empty() {
            if input.peek(LitStr) {
                found.actions.push(input.parse()?);
            } else {
                found.live = Some(live(input)?);
            }
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(found)
    }
}

fn live(input: ParseStream) -> Result<(LitStr, LitStr)> {
    let word: Ident = input.parse()?;
    if word != "live" {
        return Err(Error::new(word.span(), LIVE));
    }
    let inside;
    parenthesized!(inside in input);
    let pairs = Punctuated::<Pair, Token![,]>::parse_terminated(&inside)?;
    let of = |name: &str| {
        let mut found = pairs.iter().filter(|pair| pair.name == name);
        found.next().map(|pair| pair.action.clone())
    };
    match (of("read"), of("write"), pairs.len()) {
        (Some(read), Some(write), 2) => Ok((read, write)),
        _ => Err(Error::new(word.span(), LIVE)),
    }
}

struct Pair {
    name: Ident,
    action: LitStr,
}

impl Parse for Pair {
    fn parse(input: ParseStream) -> Result<Self> {
        let name = input.parse()?;
        input.parse::<Token![=]>()?;
        Ok(Self {
            name,
            action: input.parse()?,
        })
    }
}

fn check_live(words: &[String], (read, write): &(LitStr, LitStr)) -> Result<()> {
    for action in [read, write] {
        if !words.contains(&action.value()) {
            let known = words.join("\", \"");
            let message = format!(
                "\"{}\" is not an action of this resource: name one of \"{known}\", or add it to the list",
                action.value()
            );
            return Err(Error::new(action.span(), message));
        }
    }
    Ok(())
}

fn is_word(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 40
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

pub(crate) fn expand(arguments: &Arguments, input: &DeriveInput) -> Result<TokenStream> {
    let name = table::table_name(input)?;
    let called = &input.ident;
    let mut words = Vec::new();
    for action in &arguments.actions {
        let word = action.value();
        if !is_word(&word) || words.contains(&word) {
            let message = "an action is one word in small letters, named once";
            return Err(Error::new(action.span(), message));
        }
        words.push(word);
    }
    if words.is_empty() {
        let message = "name what can be done: #[acloud::resource(\"view\", \"edit\", \"share\")]";
        return Err(Error::new(called.span(), message));
    }
    let mut declared = serde_json::json!({
        "kind": "resource",
        "name": name,
        "actions": words,
    });
    let live = match &arguments.live {
        Some(live) => {
            check_live(&words, live)?;
            let (read, write) = live;
            declared["live"] = serde_json::json!({ "read": read.value(), "write": write.value() });
            quote! { Some((#read, #write)) }
        }
        None => quote! { None },
    };
    let fact = note::more(&declared);
    Ok(quote! {
        #input

        impl #called {
            /// The one with this id, to share it and to ask who may do what.
            pub fn item(id: impl ::std::fmt::Display) -> ::acloud::sharing::Resource {
                ::acloud::sharing::Resource::new(env!("CARGO_PKG_NAME"), #name, id)
            }
        }

        #[cfg(not(target_family = "wasm"))]
        ::acloud::__private::inventory::submit! {
            ::acloud::__private::DeclaredResource {
                name: #name,
                actions: &[#(#words),*],
                live: #live,
            }
        }

        #fact
    })
}
