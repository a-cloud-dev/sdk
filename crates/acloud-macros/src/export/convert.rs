use heck::{ToKebabCase, ToSnakeCase, ToUpperCamelCase};
use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::Ident;

use super::interface;
use super::model::{Api, Choice, Function, Record, Shape};

#[derive(Clone, Copy, PartialEq)]
enum Way {
    In,
    Out,
}

fn ident(name: &str) -> Ident {
    Ident::new(name, Span::call_site())
}

fn generated(name: &Ident) -> Ident {
    ident(&name.to_string().to_kebab_case().to_upper_camel_case())
}

fn method(name: &Ident) -> Ident {
    ident(&name.to_string().to_kebab_case().to_snake_case())
}

fn converter(way: Way, name: &Ident) -> Ident {
    let direction = if way == Way::In { "read" } else { "write" };
    format_ident!("{}_{}", direction, name.to_string().to_snake_case())
}

fn convert(way: Way, shape: &Shape, value: TokenStream) -> TokenStream {
    match shape {
        Shape::Bool | Shape::Plain(_) => value,
        Shape::Id if way == Way::In => quote!(::acloud::Id::from(#value)),
        Shape::Id => quote!(#value.get()),
        Shape::List(item) => {
            let inner = convert(way, item, quote!(item));
            quote!(#value.into_iter().map(|item| #inner).collect())
        }
        Shape::Optional(item) => {
            let inner = convert(way, item, quote!(item));
            quote!(#value.map(|item| #inner))
        }
        Shape::Named(name) => {
            let function = converter(way, name);
            quote!(#function(#value))
        }
    }
}

fn record(record: &Record) -> TokenStream {
    let author = &record.name;
    let remote = generated(author);
    let (read, write) = (converter(Way::In, author), converter(Way::Out, author));
    let to_author = record.fields.iter().map(|(name, shape)| {
        let from = method(name);
        let value = convert(Way::In, shape, quote!(value.#from));
        quote!(#name: #value)
    });
    let to_remote = record.fields.iter().map(|(name, shape)| {
        let into = method(name);
        let value = convert(Way::Out, shape, quote!(value.#name));
        quote!(#into: #value)
    });
    quote! {
        fn #read(value: exported::#remote) -> super::#author {
            super::#author { #(#to_author),* }
        }

        fn #write(value: super::#author) -> exported::#remote {
            exported::#remote { #(#to_remote),* }
        }
    }
}

fn choice(choice: &Choice) -> TokenStream {
    let author = &choice.name;
    let remote = generated(author);
    let (read, write) = (converter(Way::In, author), converter(Way::Out, author));
    let cases = &choice.cases;
    let remote_cases: Vec<Ident> = cases.iter().map(generated).collect();
    quote! {
        fn #read(value: exported::#remote) -> super::#author {
            match value {
                #(exported::#remote::#remote_cases => super::#author::#cases,)*
            }
        }

        fn #write(value: super::#author) -> exported::#remote {
            match value {
                #(super::#author::#cases => exported::#remote::#remote_cases,)*
            }
        }
    }
}

fn function(function: &Function) -> TokenStream {
    let name = &function.name;
    let exported_name = method(name);
    let parameters: Vec<Ident> = function.parameters.iter().map(|(p, _)| method(p)).collect();
    let types = function.parameters.iter().map(|(_, s)| remote_type(s));
    let values = function
        .parameters
        .iter()
        .zip(&parameters)
        .map(|((_, shape), name)| convert(Way::In, shape, quote!(#name)));
    let call = quote!(::acloud::peer::provide(|| super::#name(#(#values),*)));
    let (result, body) = match &function.result {
        Some(shape) => {
            let ty = remote_type(shape);
            let value = convert(Way::Out, shape, quote!(value));
            (ty, quote!(#call.map(|value| #value).map_err(failure)))
        }
        None => (quote!(()), quote!(#call.map_err(failure))),
    };
    quote! {
        fn #exported_name(#(#parameters: #types),*)
            -> ::std::result::Result<#result, exported::Failure>
        {
            #body
        }
    }
}

fn remote_type(shape: &Shape) -> TokenStream {
    match shape {
        Shape::Bool => quote!(bool),
        Shape::Id => quote!(i64),
        Shape::Plain("u8") => quote!(u8),
        Shape::Plain("s32") => quote!(i32),
        Shape::Plain("u32") => quote!(u32),
        Shape::Plain("s64") => quote!(i64),
        Shape::Plain("u64") => quote!(u64),
        Shape::Plain("f64") => quote!(f64),
        Shape::Plain(_) => quote!(::std::string::String),
        Shape::List(item) => {
            let inner = remote_type(item);
            quote!(::std::vec::Vec<#inner>)
        }
        Shape::Optional(item) => {
            let inner = remote_type(item);
            quote!(::std::option::Option<#inner>)
        }
        Shape::Named(name) => {
            let remote = generated(name);
            quote!(exported::#remote)
        }
    }
}

fn failure() -> TokenStream {
    quote! {
        fn failure(found: ::acloud::peer::Failure) -> exported::Failure {
            use ::acloud::peer::Failure as Found;
            match found {
                Found::NotFound => exported::Failure::NotFound,
                Found::Denied => exported::Failure::Denied,
                Found::Invalid(message) => exported::Failure::Invalid(message),
                Found::Conflict(message) => exported::Failure::Conflict(message),
                Found::Limit(message) => exported::Failure::Limit(message),
                Found::Unavailable => exported::Failure::Unavailable,
            }
        }
    }
}

pub(super) fn expand(plugin: &str, version: &str, api: &Api) -> TokenStream {
    let description = interface::text(plugin, version, api);
    let world = interface::WORLD;
    let package = ident(&plugin.to_snake_case());
    let records = api.records.iter().map(record);
    let choices = api.choices.iter().map(choice);
    let functions = api.functions.iter().map(function);
    let failure = failure();
    quote! {
        #[cfg(target_family = "wasm")]
        #[doc(hidden)]
        #[allow(unsafe_code)]
        mod acloud_export {
            ::acloud::wit_bindgen::generate!({
                inline: #description,
                world: #world,
                runtime_path: "::acloud::wit_bindgen::rt",
                generate_all,
            });

            use exports::plugin::#package::api as exported;

            struct Provider;

            #(#records)*
            #(#choices)*
            #failure

            impl exported::Guest for Provider {
                #(#functions)*
            }

            export!(Provider);
        }
    }
}
