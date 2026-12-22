use proc_macro2::TokenStream;
use quote::quote;
use syn::{ItemFn, Result};

use super::wit::{self, Export};

pub(crate) fn expand(function: &ItemFn) -> Result<TokenStream> {
    let called = &function.sig.ident;
    let export = wit::module(&Export::Search, "search", export(called));
    Ok(quote! {
        #function

        #export

        #[cfg(not(target_family = "wasm"))]
        ::acloud::__private::inventory::submit! {
            ::acloud::__private::SearchHandler(|after, limit| {
                ::acloud::search::handle(after, limit, #called)
            })
        }
    })
}

fn export(called: &syn::Ident) -> TokenStream {
    quote! {
        impl wit::Guest for Handler {
            fn entries(
                after: Option<::std::string::String>,
                limit: u32,
            ) -> ::std::result::Result<wit::EntryPage, ::std::string::String> {
                let batch = ::acloud::search::handle(after, limit, super::#called)?;
                let entries = batch.entries.into_iter().map(|entry| wit::Entry {
                    id: entry.id,
                    about: entry.about.into_iter().map(|about| acloud::platform::types::Subject {
                        kind: about.kind,
                        id: about.id,
                    }).collect(),
                    title: entry.title,
                    text: entry.text,
                    path: entry.path,
                    changed_at: entry.changed_at.unix_micros(),
                });
                Ok(wit::EntryPage {
                    entries: entries.collect(),
                    next: batch.next,
                })
            }
        }
    }
}
