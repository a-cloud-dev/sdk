use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote, quote_spanned};
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::{Error, FnArg, Ident, ItemFn, LitStr, Pat, PatType, Result, ReturnType, Token};

use crate::{note, types};

pub(crate) struct Arguments {
    pub(crate) path: LitStr,
    pub(crate) read_only: bool,
}

impl Parse for Arguments {
    fn parse(input: ParseStream) -> Result<Self> {
        let path = input.parse::<LitStr>().map_err(|error| {
            Error::new(
                error.span(),
                "a route needs a path, like #[get(\"/notes\")]",
            )
        })?;
        let mut read_only = false;
        if input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let flag = input.parse::<Ident>()?;
            if flag != "read_only" {
                return Err(Error::new(
                    flag.span(),
                    "only `read_only` can follow the path",
                ));
            }
            read_only = true;
        }
        Ok(Self { path, read_only })
    }
}

const MAX_PLACEHOLDERS: usize = 8;

const FROM_REQUEST: [&str; 5] = ["Json", "Query", "Page", "Request", "Blob"];

fn placeholders(path: &LitStr) -> Result<Vec<String>> {
    let text = path.value();
    if !text.starts_with('/') {
        return Err(Error::new(path.span(), "a route path starts with /"));
    }
    let mut names = Vec::new();
    for part in text.split('/') {
        let inner = part.strip_prefix('{').and_then(|p| p.strip_suffix('}'));
        match inner {
            Some(name) if !name.is_empty() => names.push(name.to_owned()),
            None if !part.contains(['{', '}']) => {}
            _ => {
                let message = "a placeholder is a whole part of the path, like /notes/{id}";
                return Err(Error::new(path.span(), message));
            }
        }
    }
    Ok(names)
}

fn typed(argument: &FnArg) -> Result<(&Ident, &PatType)> {
    let message = "a route argument needs a name, like `id: Id`";
    let FnArg::Typed(typed) = argument else {
        return Err(Error::new(argument.span(), message));
    };
    match typed.pat.as_ref() {
        Pat::Ident(pattern) => Ok((&pattern.ident, typed)),
        other => Err(Error::new(other.span(), message)),
    }
}

fn value_of(
    argument: &FnArg,
    path: &LitStr,
    placeholders: &[String],
    used: &mut Vec<usize>,
) -> Result<TokenStream> {
    let (name, argument) = typed(argument)?;
    let ty = &argument.ty;
    let from_request = types::name(ty).is_some_and(|n| FROM_REQUEST.contains(&n.as_str()));
    if from_request {
        return Ok(quote_spanned! {ty.span()=>
            <#ty as ::acloud::http::FromRequest>::from_request(request)?
        });
    }
    let Some(at) = placeholders.iter().position(|found| name == found) else {
        let message = format!(
            "`{name}` is not part of the path \"{}\"; add {{{name}}} to the path, \
             or take Json<T>, Query<T>, Page or Request",
            path.value()
        );
        return Err(Error::new(name.span(), message));
    };
    used.push(at);
    Ok(quote_spanned! {ty.span()=> ::acloud::http::path_value::<#ty>(values, #at)? })
}

fn check_shape(function: &ItemFn) -> Result<()> {
    let signature = &function.sig;
    if let Some(token) = &signature.asyncness {
        return Err(Error::new(
            token.span(),
            "a route is an ordinary fn, not async",
        ));
    }
    if !signature.generics.params.is_empty() {
        return Err(Error::new(
            signature.generics.span(),
            "a route cannot be generic",
        ));
    }
    if matches!(signature.output, ReturnType::Default) {
        let message = "a route returns Result<Json<T>>, Result<Response> or Result<()>";
        return Err(Error::new(signature.ident.span(), message));
    }
    Ok(())
}

pub(crate) fn expand(
    method: &str,
    arguments: &Arguments,
    function: &ItemFn,
) -> Result<TokenStream> {
    let (_, values) = values(arguments, function)?;
    Ok(register(method, arguments, function, &values))
}

/// How many parts of the path are placeholders, and how each argument is read.
pub(crate) fn values(
    arguments: &Arguments,
    function: &ItemFn,
) -> Result<(usize, Vec<TokenStream>)> {
    check_shape(function)?;
    let path = &arguments.path;
    let names = placeholders(path)?;
    if names.len() > MAX_PLACEHOLDERS {
        let message = "a path has at most 8 placeholders";
        return Err(Error::new(path.span(), message));
    }
    let mut used = Vec::new();
    let values = function
        .sig
        .inputs
        .iter()
        .map(|argument| value_of(argument, path, &names, &mut used))
        .collect::<Result<Vec<_>>>()?;
    if let Some(unused) = (0..names.len()).find(|at| !used.contains(at)) {
        let name = &names[unused];
        let message = format!("the path has {{{name}}} but no argument is named `{name}`");
        return Err(Error::new(path.span(), message));
    }
    Ok((names.len(), values))
}

/// The test of a path, written out part by part.
pub(crate) fn matcher(path: &str) -> TokenStream {
    let mut found = 0usize;
    let steps = path.split('/').filter(|part| !part.is_empty()).map(|part| {
        if part.starts_with('{') {
            let at = found;
            found += 1;
            quote! {
                let Some((value, rest)) = ::acloud::http::placeholder(rest) else {
                    return false;
                };
                values[#at] = value;
            }
        } else {
            quote! {
                let Some(rest) = ::acloud::http::literal(rest, #part) else {
                    return false;
                };
            }
        }
    });
    let steps: Vec<TokenStream> = steps.collect();
    quote! {
        #[allow(unused_variables)]
        fn matches<'p>(rest: &'p str, values: &mut ::acloud::__private::Found<'p>) -> bool {
            #(#steps)*
            ::acloud::http::finished(rest)
        }
    }
}

fn values_in(path: &str) -> usize {
    path.matches('{').count()
}

fn fact(method: &str, path: &LitStr) -> TokenStream {
    note::record(&serde_json::json!({
        "kind": "route",
        "method": method.to_lowercase(),
        "path": path.value(),
    }))
}

fn register(
    method: &str,
    arguments: &Arguments,
    function: &ItemFn,
    values: &[TokenStream],
) -> TokenStream {
    let name = &function.sig.ident;
    let path = &arguments.path;
    let read_only = arguments.read_only;
    let method_name = Ident::new(method, Span::call_site());
    let locals: Vec<Ident> = (0..values.len()).map(|at| format_ident!("a{at}")).collect();
    let span = match &function.sig.output {
        ReturnType::Type(_, ty) => ty.span(),
        ReturnType::Default => name.span(),
    };
    let respond = quote_spanned! {span=> ::acloud::http::Respond::respond(#name(#(#locals),*)) };
    let note = fact(method, path);
    let matcher = matcher(&path.value());
    let placeholders = values_in(&path.value());
    quote! {
        #function

        const _: () = {
            #matcher

            #[allow(unused_variables)]
            fn handler(
                request: &::acloud::http::Request,
                values: &[&str],
            ) -> ::acloud::Result<::acloud::http::Response> {
                #(let #locals = #values;)*
                #respond
            }

            ::acloud::__private::inventory::submit! {
                ::acloud::__private::Route {
                    method: ::acloud::http::Method::#method_name,
                    placeholders: #placeholders,
                    matches,
                    read_only: #read_only,
                    handler,
                }
            }
            #note
        };
    }
}
