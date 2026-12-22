use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{Error, ItemFn, ItemMod, Path, Result};

use super::wit::{self, Export};
use crate::note;

fn subscription(event: &Path) -> TokenStream {
    let start = format!(r#"{}{{"kind":"subscription","source":""#, note::start());
    let between = r#"","name":""#;
    let end = format!(r#""}}{}"#, note::end());
    note::joined(&[
        quote!(#start),
        quote!(#event.source()),
        quote!(#between),
        quote!(#event.name()),
        quote!(#end),
    ])
}

fn named(attribute: &syn::Attribute, function: &ItemFn) -> Result<Path> {
    let event: Path = attribute.parse_args().map_err(|error| {
        let message = "name the event itself: #[on(projects::ITEM_CHANGED)]";
        Error::new(error.span(), message)
    })?;
    if function.sig.inputs.len() != 1 {
        let message = "a handler takes what the event is about: an `Id`, a `String` \
                       or the whole `Delivery`";
        return Err(Error::new_spanned(&function.sig, message));
    }
    Ok(event)
}

pub(crate) fn expand(mut module: ItemMod) -> Result<TokenStream> {
    let mut arms = Vec::new();
    let mut facts = Vec::new();
    let mut heard = Vec::new();
    for (attribute, function) in super::marked(&mut module, &["on"])? {
        let event = named(&attribute, &function)?;
        let written = event.to_token_stream().to_string();
        if heard.contains(&written) {
            let message = "one handler for each event: put the work of both into one";
            return Err(Error::new_spanned(&event, message));
        }
        heard.push(written);
        let called = &function.sig.ident;
        arms.push(quote! {
            if #event.is(delivery) {
                return Some(::acloud::events::handle(delivery.clone(), #called));
            }
        });
        facts.push(subscription(&event));
    }
    let export = wit::module(&Export::Events, "events", export());
    let generated = quote! {
        fn acloud_dispatch(
            delivery: &::acloud::events::Delivery,
        ) -> Option<::std::result::Result<(), ::std::string::String>> {
            #(#arms)*
            None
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
                let delivery = ::acloud::events::Delivery {
                    id: found.id,
                    source: found.source,
                    name: found.name,
                    subject: ::acloud::Subject {
                        kind: found.subject.kind,
                        id: found.subject.id,
                    },
                    at: ::acloud::Timestamp::from_unix_micros(found.at),
                };
                super::acloud_dispatch(&delivery)
                    .unwrap_or_else(|| Err("this event is not expected".to_owned()))
            }
        }
    }
}
