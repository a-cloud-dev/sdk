use proc_macro2::TokenStream;
use quote::quote;
use syn::{Attribute, Error, FnArg, Ident, ItemFn, ItemMod, Meta, Result};

use super::wit::{self, Export};

fn is_raw(attribute: &Attribute) -> Result<bool> {
    if matches!(attribute.meta, Meta::Path(_)) {
        return Ok(false);
    }
    let written: Ident = attribute.parse_args()?;
    if written == "raw" {
        Ok(true)
    } else {
        let message = "write #[webhook] or #[webhook(raw)]";
        Err(Error::new_spanned(&written, message))
    }
}

fn arm(attribute: &Attribute, function: &ItemFn) -> Result<TokenStream> {
    let called = &function.sig.ident;
    let name = called.to_string();
    let inputs: Vec<&FnArg> = function.sig.inputs.iter().collect();
    if inputs.len() != 2 {
        let message = "a webhook takes what it is about and what was sent";
        return Err(Error::new(called.span(), message));
    }
    Ok(if is_raw(attribute)? {
        quote!(#name => Some(::acloud::webhooks::handle_raw(about, body, #called)),)
    } else {
        quote!(#name => Some(::acloud::webhooks::handle(about, body, #called)),)
    })
}

pub(crate) fn expand(mut module: ItemMod) -> Result<TokenStream> {
    let arms = super::marked(&mut module, &["webhook"])?
        .iter()
        .map(|(attribute, function)| arm(attribute, function))
        .collect::<Result<Vec<_>>>()?;
    let export = wit::module(&Export::Webhooks, "webhooks", export());
    let generated = quote! {
        #[allow(unused_variables)]
        fn acloud_dispatch(
            name: &str,
            about: &str,
            body: &[u8],
        ) -> Option<::std::result::Result<(), ::std::string::String>> {
            match name {
                #(#arms)*
                _ => None,
            }
        }

        #export

        #[cfg(not(target_family = "wasm"))]
        ::acloud::__private::inventory::submit! {
            ::acloud::__private::WebhookHandler(acloud_dispatch)
        }
    };
    super::append(module, generated)
}

fn export() -> TokenStream {
    quote! {
        impl wit::Guest for Handler {
            fn handle(
                delivery: wit::Delivery,
            ) -> ::std::result::Result<(), ::std::string::String> {
                super::acloud_dispatch(&delivery.name, &delivery.about, &delivery.body)
                    .unwrap_or_else(|| Err("there is no webhook of this name".to_owned()))
            }
        }
    }
}
