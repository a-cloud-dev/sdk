use heck::ToShoutySnakeCase;
use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Error, FnArg, Ident, ItemFn, ItemMod, Result};

use super::wit::{self, Export};
use crate::note;

struct Job {
    constant: TokenStream,
    arm: TokenStream,
    fact: TokenStream,
}

fn job(function: &ItemFn) -> Result<Job> {
    let called = &function.sig.ident;
    let name = called.to_string();
    let inputs: Vec<&FnArg> = function.sig.inputs.iter().collect();
    let (input, run) = match inputs.as_slice() {
        [] => (
            quote!(()),
            quote!(::acloud::jobs::handle_empty(attempt, #called)),
        ),
        [FnArg::Typed(typed)] => {
            let ty = &typed.ty;
            (
                quote!(#ty),
                quote!(::acloud::jobs::handle(input, attempt, #called)),
            )
        }
        _ => {
            let message = "a job takes nothing or one value";
            return Err(Error::new(called.span(), message));
        }
    };
    let constant = Ident::new(&name.to_shouty_snake_case(), Span::call_site());
    Ok(Job {
        constant: quote! {
            pub const #constant: ::acloud::jobs::Job<#input> = ::acloud::jobs::Job::new(#name);
        },
        arm: quote!(#name => Some(#run),),
        fact: note::more(&serde_json::json!({ "kind": "job", "name": name })),
    })
}

pub(crate) fn expand(mut module: ItemMod) -> Result<TokenStream> {
    let jobs = super::marked(&mut module, &["job"])?
        .iter()
        .map(|(_, function)| job(function))
        .collect::<Result<Vec<_>>>()?;
    let constants = jobs.iter().map(|job| &job.constant);
    let arms = jobs.iter().map(|job| &job.arm);
    let facts = jobs.iter().map(|job| &job.fact);
    let export = wit::module(&Export::Jobs, "jobs", export());
    let generated = quote! {
        #(#constants)*

        #[allow(unused_variables)]
        fn acloud_dispatch(
            name: &str,
            input: &str,
            attempt: u32,
        ) -> Option<::std::result::Result<(), ::std::string::String>> {
            match name {
                #(#arms)*
                _ => None,
            }
        }

        #export

        #[cfg(not(target_family = "wasm"))]
        ::acloud::__private::inventory::submit! {
            ::acloud::__private::JobHandler(acloud_dispatch)
        }

        #(#facts)*
    };
    super::append(module, generated)
}

fn export() -> TokenStream {
    quote! {
        impl wit::Guest for Handler {
            fn handle(run: wit::Run) -> ::std::result::Result<(), ::std::string::String> {
                super::acloud_dispatch(&run.name, &run.input, run.attempt)
                    .unwrap_or_else(|| Err("there is no job of this name".to_owned()))
            }
        }
    }
}
