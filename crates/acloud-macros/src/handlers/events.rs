use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, ItemMod, LitStr, Result};

use super::wit::{self, Export};
use crate::note;

pub(crate) fn expand(mut module: ItemMod) -> Result<TokenStream> {
    let mut arms = Vec::new();
    let mut facts = Vec::new();
    for (attribute, function) in super::marked(&mut module, &["on"])? {
        let written: LitStr = attribute.parse_args()?;
        let text = written.value();
        let Some((source, name)) = text.split_once('/') else {
            let message = "say whose event it is: #[on(\"projects/item-changed\")]";
            return Err(Error::new(written.span(), message));
        };
        let called = &function.sig.ident;
        arms.push(quote! {
            (#source, #name) => Some(::acloud::events::handle(event.clone(), #called)),
        });
        facts.push(note::more(&serde_json::json!({
            "kind": "subscription",
            "source": source,
            "name": name,
        })));
    }
    let export = wit::module(&Export::Events, "events", export());
    let generated = quote! {
        fn acloud_dispatch(
            event: &::acloud::events::Event,
        ) -> Option<::std::result::Result<(), ::std::string::String>> {
            match (event.source.as_str(), event.name.as_str()) {
                #(#arms)*
                _ => None,
            }
        }

        #export

        #[cfg(not(target_family = "wasm"))]
        ::acloud::__private::inventory::submit! {
            ::acloud::__private::EventHandler(acloud_dispatch)
        }

        #(#facts)*
    };
    super::append(module, generated)
}

fn export() -> TokenStream {
    quote! {
        impl wit::Guest for Handler {
            fn handle(found: wit::Event) -> ::std::result::Result<(), ::std::string::String> {
                let event = ::acloud::events::Event {
                    id: found.id,
                    source: found.source,
                    name: found.name,
                    subject: ::acloud::Subject {
                        kind: found.subject.kind,
                        id: found.subject.id,
                    },
                    at: ::acloud::Timestamp::from_unix_micros(found.at),
                };
                super::acloud_dispatch(&event)
                    .unwrap_or_else(|| Err("this event is not expected".to_owned()))
            }
        }
    }
}
