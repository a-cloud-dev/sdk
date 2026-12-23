use heck::ToShoutySnakeCase;
use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{
    Attribute, Error, Expr, ExprLit, FnArg, Ident, ItemFn, ItemMod, Lit, Meta, MetaNameValue,
    Result,
};

use super::wit::{self, Export};
use crate::note;

struct Job {
    constant: TokenStream,
    arm: TokenStream,
    fact: TokenStream,
}

/// When a job runs without being queued.
enum Schedule {
    Every(String),
    Daily(String),
}

fn is_interval(text: &str) -> bool {
    let number = text.strip_suffix(['m', 'h', 'd']);
    number.is_some_and(|n| n.parse::<u32>().is_ok_and(|n| n > 0))
}

fn is_time(text: &str) -> bool {
    let below =
        |part: &str, limit: u8| part.len() == 2 && part.parse::<u8>().is_ok_and(|n| n < limit);
    let parts = text.split_once(':');
    parts.is_some_and(|(hour, minute)| below(hour, 24) && below(minute, 60))
}

fn schedule(attribute: &Attribute) -> Result<Option<Schedule>> {
    if matches!(attribute.meta, Meta::Path(_)) {
        return Ok(None);
    }
    let written: MetaNameValue = attribute.parse_args()?;
    let message = "write #[job(every = \"1h\")] or #[job(daily = \"03:00\")]";
    let Expr::Lit(ExprLit {
        lit: Lit::Str(text),
        ..
    }) = &written.value
    else {
        return Err(Error::new_spanned(&written, message));
    };
    let value = text.value();
    if written.path.is_ident("every") && is_interval(&value) {
        Ok(Some(Schedule::Every(value)))
    } else if written.path.is_ident("daily") && is_time(&value) {
        Ok(Some(Schedule::Daily(value)))
    } else {
        Err(Error::new_spanned(&written, message))
    }
}

fn job(attribute: &Attribute, function: &ItemFn) -> Result<Job> {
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
    let mut fact = serde_json::json!({ "kind": "job", "name": name });
    if let Some(found) = schedule(attribute)? {
        if !inputs.is_empty() {
            let message = "a job that runs on its own takes nothing";
            return Err(Error::new(called.span(), message));
        }
        match found {
            Schedule::Every(value) => fact["every"] = value.into(),
            Schedule::Daily(value) => fact["daily"] = value.into(),
        }
    }
    let constant = Ident::new(&name.to_shouty_snake_case(), Span::call_site());
    Ok(Job {
        constant: quote! {
            pub const #constant: ::acloud::jobs::Job<#input> = ::acloud::jobs::Job::new(#name);

            #[cfg(not(target_family = "wasm"))]
            ::acloud::__private::inventory::submit! {
                ::acloud::__private::DeclaredJob(#name)
            }
        },
        arm: quote!(#name => Some(#run),),
        fact: note::more(&fact),
    })
}

pub(crate) fn expand(mut module: ItemMod) -> Result<TokenStream> {
    let jobs = super::marked(&mut module, &["job"])?
        .iter()
        .map(|(attribute, function)| job(attribute, function))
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
