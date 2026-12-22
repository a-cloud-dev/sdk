use proc_macro2::TokenStream;
use quote::quote;
use syn::punctuated::Punctuated;
use syn::{DeriveInput, Error, LitStr, Result, Token};

use crate::{note, table};

pub(crate) type Actions = Punctuated<LitStr, Token![,]>;

fn is_word(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 40
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

pub(crate) fn expand(actions: &Actions, input: &DeriveInput) -> Result<TokenStream> {
    let name = table::table_name(input)?;
    let called = &input.ident;
    let mut words = Vec::new();
    for action in actions {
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
    let fact = note::more(&serde_json::json!({
        "kind": "resource",
        "name": name,
        "actions": words,
    }));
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
            }
        }

        #fact
    })
}
