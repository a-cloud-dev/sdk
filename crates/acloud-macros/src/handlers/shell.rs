use proc_macro2::TokenStream;
use quote::quote;
use syn::{ItemMod, Result};

use super::wit::{self, Export};

pub(crate) fn expand(mut module: ItemMod) -> Result<TokenStream> {
    let found = super::marked(&mut module, &["badge", "agenda"])?;
    let mut badge = quote!(|| Ok(0));
    let mut agenda = quote!(|_, _, _| Ok(::std::vec::Vec::new()));
    for (attribute, function) in &found {
        let called = &function.sig.ident;
        if attribute
            .path()
            .segments
            .last()
            .is_some_and(|last| last.ident == "badge")
        {
            badge = quote!(#called);
        } else {
            agenda = quote!(#called);
        }
    }
    let export = wit::module(&Export::Shell, "shell", export());
    let generated = quote! {
        fn acloud_badge() -> ::std::result::Result<u32, ::std::string::String> {
            ::acloud::shell::badge(#badge)
        }

        fn acloud_agenda(
            start: ::acloud::Timestamp,
            end: ::acloud::Timestamp,
            limit: u32,
        ) -> ::std::result::Result<
            ::std::vec::Vec<::acloud::shell::AgendaEntry>,
            ::std::string::String,
        > {
            ::acloud::shell::agenda(start, end, limit, #agenda)
        }

        #export

        #[cfg(not(target_family = "wasm"))]
        ::acloud::__private::inventory::submit! {
            ::acloud::__private::ShellHandler {
                badge: acloud_badge,
                agenda: acloud_agenda,
            }
        }
    };
    super::append(module, generated)
}

fn export() -> TokenStream {
    quote! {
        impl wit::Guest for Handler {
            fn badge() -> ::std::result::Result<u32, ::std::string::String> {
                super::acloud_badge()
            }

            fn agenda(
                start: i64,
                end: i64,
                limit: u32,
            ) -> ::std::result::Result<
                ::std::vec::Vec<wit::AgendaEntry>,
                ::std::string::String,
            > {
                let time = ::acloud::Timestamp::from_unix_micros;
                let found = super::acloud_agenda(time(start), time(end), limit)?;
                let entries = found.into_iter().map(|entry| wit::AgendaEntry {
                    about: acloud::platform::types::Subject {
                        kind: entry.about.kind,
                        id: entry.about.id,
                    },
                    title: entry.title,
                    detail: entry.detail,
                    path: entry.path,
                    starts_at: entry.starts_at.map(::acloud::Timestamp::unix_micros),
                });
                Ok(entries.collect())
            }
        }
    }
}
