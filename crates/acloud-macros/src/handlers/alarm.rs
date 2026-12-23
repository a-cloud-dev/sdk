use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, ItemFn, Result};

use super::wit::{self, Export};
use crate::note;

pub(crate) fn expand(function: &ItemFn) -> Result<TokenStream> {
    if function.sig.inputs.len() != 1 {
        let message = "the alarm handler takes the Alarm";
        return Err(Error::new_spanned(&function.sig, message));
    }
    let called = &function.sig.ident;
    let fact = note::more(&serde_json::json!({
        "kind": "subscription",
        "source": "platform",
        "name": "collection.alarm",
    }));
    let export = wit::module(&Export::Alarm, "alarm", export());
    Ok(quote! {
        #function

        fn acloud_alarm(
            alarm: ::acloud::collections::Alarm,
        ) -> ::std::result::Result<(), ::std::string::String> {
            ::acloud::collections::handle_alarm(alarm, #called)
        }

        #export

        #[cfg(not(target_family = "wasm"))]
        ::acloud::__private::inventory::submit! {
            ::acloud::__private::AlarmHandler(acloud_alarm)
        }

        #fact
    })
}

fn export() -> TokenStream {
    quote! {
        impl wit::Guest for Handler {
            fn handle(found: wit::Alarm) -> ::std::result::Result<(), ::std::string::String> {
                let alarm = ::acloud::collections::Alarm::handed(
                    found.id,
                    found.person,
                    ::acloud::collections::Key::new(found.key.collection, found.key.uid),
                    found.title,
                    ::acloud::Timestamp::from_unix_seconds(found.start),
                    ::acloud::Subject {
                        kind: found.about.kind,
                        id: found.about.id,
                    },
                );
                super::acloud_alarm(alarm)
            }
        }
    }
}
