use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{DeriveInput, Error, Ident, LitStr, Result, Token, parenthesized};

use crate::{note, table};

const TO_SEE: &str = "say which action a person needs to see one: add \"view\", or name another of the actions with to_see = \"..\"";
const LIVE: &str = "say who may do what in the live room: live(read = \"view\", write = \"edit\") or live(guarded)";

pub(crate) struct Arguments {
    actions: Vec<LitStr>,
    live: Option<Live>,
    to_see: Option<LitStr>,
}

enum Live {
    Shares(LitStr, LitStr),
    Guarded(Ident),
}

impl Parse for Arguments {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut found = Self {
            actions: Vec::new(),
            live: None,
            to_see: None,
        };
        while !input.is_empty() {
            if input.peek(LitStr) {
                found.actions.push(input.parse()?);
            } else if input.peek2(Token![=]) {
                found.to_see = Some(to_see(input)?);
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

fn to_see(input: ParseStream) -> Result<LitStr> {
    let word: Ident = input.parse()?;
    if word != "to_see" {
        return Err(Error::new(word.span(), TO_SEE));
    }
    input.parse::<Token![=]>()?;
    input.parse()
}

/// The action a person needs to be shown a thing of this kind.
fn seeing(words: &[String], named: Option<&LitStr>, at: &Ident) -> Result<String> {
    let Some(named) = named else {
        return match words.iter().any(|word| word == "view") {
            true => Ok("view".to_owned()),
            false => Err(Error::new(at.span(), TO_SEE)),
        };
    };
    if words.contains(&named.value()) {
        return Ok(named.value());
    }
    let message = format!(
        "\"{}\" is not an action of this resource: name one of \"{}\", or add it to the list",
        named.value(),
        words.join("\", \"")
    );
    Err(Error::new(named.span(), message))
}

fn live(input: ParseStream) -> Result<Live> {
    let word: Ident = input.parse()?;
    if word != "live" {
        return Err(Error::new(word.span(), LIVE));
    }
    let inside;
    parenthesized!(inside in input);
    if inside.peek(Ident) && !inside.peek2(Token![=]) {
        let said: Ident = inside.parse()?;
        return match said == "guarded" && inside.is_empty() {
            true => Ok(Live::Guarded(said)),
            false => Err(Error::new(said.span(), LIVE)),
        };
    }
    let pairs = Punctuated::<Pair, Token![,]>::parse_terminated(&inside)?;
    let of = |name: &str| {
        let mut found = pairs.iter().filter(|pair| pair.name == name);
        found.next().map(|pair| pair.action.clone())
    };
    match (of("read"), of("write"), pairs.len()) {
        (Some(read), Some(write), 2) => Ok(Live::Shares(read, write)),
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

fn check_live(words: &[String], live: &Live) -> Result<(serde_json::Value, TokenStream)> {
    let known = words.join("\", \"");
    match live {
        Live::Shares(read, write) => {
            for action in [read, write] {
                if !words.contains(&action.value()) {
                    let message = format!(
                        "\"{}\" is not an action of this resource: name one of \"{known}\", or add it to the list",
                        action.value()
                    );
                    return Err(Error::new(action.span(), message));
                }
            }
            Ok((
                serde_json::json!({ "read": read.value(), "write": write.value() }),
                quote! { Some(::acloud::__private::LiveRoom::Shares(#read, #write)) },
            ))
        }
        Live::Guarded(said) => {
            if !words.iter().any(|word| word == "share") {
                let message =
                    "live(guarded) needs the action \"share\": who holds it says the guard";
                return Err(Error::new(said.span(), message));
            }
            Ok((
                serde_json::json!("guarded"),
                quote! { Some(::acloud::__private::LiveRoom::Guarded) },
            ))
        }
    }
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
    let sees = seeing(&words, arguments.to_see.as_ref(), called)?;
    let mut declared = serde_json::json!({
        "kind": "resource",
        "name": name,
        "actions": words,
    });
    if let Some(named) = &arguments.to_see {
        declared["to_see"] = named.value().into();
    }
    let live = match &arguments.live {
        Some(live) => {
            let (said, built) = check_live(&words, live)?;
            declared["live"] = said;
            built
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
                sees: #sees,
                live: #live,
            }
        }

        #fact
    })
}
