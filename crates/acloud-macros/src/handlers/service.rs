use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{
    Attribute, Error, FnArg, Ident, Item, ItemFn, ItemMod, LitInt, Pat, Result, ReturnType, Token,
    Type, parse_quote,
};

use super::wit::{self, Export};
use crate::note;

const HOW: &str = "write #[port(7500, secure)] to encrypt from the start, \
                   #[port(7500, secure_later)] to switch later or \
                   #[port(7500, plain)] for no encryption";

struct Written {
    number: u16,
    encryption: &'static str,
}

impl Parse for Written {
    fn parse(input: ParseStream) -> Result<Self> {
        let number: LitInt = input.parse()?;
        let how = |span| Error::new(span, HOW);
        if input.is_empty() {
            return Err(how(number.span()));
        }
        input.parse::<Token![,]>()?;
        let word: Ident = input.parse()?;
        let encryption = match word.to_string().as_str() {
            "secure" => "always",
            "secure_later" => "later",
            "plain" => "none",
            _ => return Err(how(word.span())),
        };
        if !input.is_empty() {
            return Err(how(input.span()));
        }
        let span = number.span();
        let number: u16 = number.base10_parse()?;
        if number == 0 {
            return Err(Error::new(span, "a port is a number from 1 to 65535"));
        }
        Ok(Self { number, encryption })
    }
}

struct Port {
    arm: TokenStream,
    entry: TokenStream,
    fact: TokenStream,
}

fn port(attribute: &Attribute, function: &ItemFn) -> Result<Port> {
    let called = &function.sig.ident;
    if function.sig.asyncness.is_none() || function.sig.inputs.len() != 1 {
        let message = "write async fn name(client: Connection) -> Result<()>";
        return Err(Error::new(called.span(), message));
    }
    let Written { number, encryption } = attribute.parse_args()?;
    let name = called.to_string().replace('_', "-");
    let fact = serde_json::json!({
        "kind": "port", "name": name, "port": number, "encryption": encryption,
    });
    Ok(Port {
        arm: quote!(#name => Some(::std::boxed::Box::pin(#called(connection))),),
        entry: quote!((#name, #number, #encryption)),
        fact: note::more(&fact),
    })
}

/// Turns the function into one that hands its values to the server and is
/// awaited. The body moves into the arm that the server calls.
fn step(function: &mut ItemFn) -> Result<TokenStream> {
    let called = function.sig.ident.clone();
    if function.sig.asyncness.is_some() {
        let message = "a step is an ordinary function, without async";
        return Err(Error::new(called.span(), message));
    }
    let ReturnType::Type(_, answer) = function.sig.output.clone() else {
        return Err(Error::new(called.span(), "a step returns a Result"));
    };
    let mut names: Vec<Ident> = Vec::new();
    let mut types: Vec<Type> = Vec::new();
    for input in &function.sig.inputs {
        let FnArg::Typed(typed) = input else {
            return Err(Error::new_spanned(input, "a step has no self"));
        };
        let Pat::Ident(name) = typed.pat.as_ref() else {
            return Err(Error::new_spanned(typed, "give this value a plain name"));
        };
        if matches!(typed.ty.as_ref(), Type::Reference(_)) {
            let message = "a step takes values of its own, such as String instead of &str";
            return Err(Error::new_spanned(typed, message));
        }
        names.push(name.ident.clone());
        types.push(typed.ty.as_ref().clone());
    }
    let mut original = function.clone();
    original.vis = syn::Visibility::Inherited;
    let name = called.to_string();
    for input in &mut function.sig.inputs {
        if let FnArg::Typed(typed) = input
            && let Pat::Ident(pattern) = typed.pat.as_mut()
        {
            pattern.mutability = None;
        }
    }
    function.sig.output = parse_quote! {
        -> ::acloud::service::Step<<#answer as ::acloud::service::Answer>::Value>
    };
    function.block = parse_quote!({ ::acloud::service::Step::new(#name, &(#(#names,)*)) });
    function.attrs.push(parse_quote!(#[track_caller]));
    Ok(quote! {
        #name => {
            #original
            ::acloud::service::answer(input, |(#(#names,)*): (#(#types,)*)| #called(#(#names),*))
        }
    })
}

fn steps(module: &mut ItemMod) -> Result<Vec<TokenStream>> {
    let mut arms = Vec::new();
    for item in super::items(module)? {
        if let Item::Fn(function) = item
            && super::take(function, &["step"]).is_some()
        {
            arms.push(step(function)?);
        }
    }
    Ok(arms)
}

pub(crate) fn expand(mut module: ItemMod) -> Result<TokenStream> {
    let steps = steps(&mut module)?;
    let ports = super::marked(&mut module, &["port"])?
        .iter()
        .map(|(attribute, function)| port(attribute, function))
        .collect::<Result<Vec<_>>>()?;
    let arms = ports.iter().map(|port| &port.arm);
    let entries = ports.iter().map(|port| &port.entry);
    let facts = ports.iter().map(|port| &port.fact);
    let tell = tell(&module);
    let export = wit::module(&Export::Service, "service", export());
    let generated = quote! {
        fn acloud_open(
            port: &str,
            connection: ::acloud::service::Connection,
        ) -> Option<::acloud::service::Task> {
            match port {
                #(#arms)*
                _ => None,
            }
        }

        fn acloud_step(
            name: &str,
            input: &[u8],
        ) -> ::std::result::Result<::std::vec::Vec<u8>, ::std::string::String> {
            if let Some(answer) = ::acloud::service::own(name, input) {
                return answer;
            }
            match name {
                #(#steps)*
                _ => Err("there is no step of this name".to_owned()),
            }
        }

        #tell

        #export

        #[cfg(not(target_family = "wasm"))]
        ::acloud::__private::inventory::submit! {
            ::acloud::__private::ServiceHandler {
                open: acloud_open,
                ports: &[#(#entries),*],
                step: acloud_step,
            }
        }

        #(#facts)*
    };
    super::append(module, generated)
}

/// How the rest of the plugin reaches the connections. A module with a `tell` of
/// its own keeps that one.
fn tell(module: &ItemMod) -> Option<TokenStream> {
    let items = module.content.as_ref().map(|(_, items)| items);
    let is_taken = items
        .into_iter()
        .flatten()
        .any(|item| matches!(item, Item::Fn(function) if function.sig.ident == "tell"));
    (!is_taken).then(|| {
        quote! {
            /// Tells the connections that listen to this name, on every server,
            /// once the changes are saved. At most 4 KiB.
            #[allow(dead_code)]
            #[track_caller]
            pub(crate) fn tell(
                name: impl ::std::convert::AsRef<str>,
                text: impl ::std::convert::AsRef<str>,
            ) -> ::acloud::Result<()> {
                ::acloud::service::tell(name.as_ref(), text.as_ref())
            }
        }
    })
}

fn export() -> TokenStream {
    quote! {
        impl wit::Guest for Handler {
            fn run() {
                ::acloud::service::run(super::acloud_open);
            }
        }

        impl exports::acloud::service::steps::Guest for Handler {
            fn run(
                name: ::std::string::String,
                input: ::std::vec::Vec<u8>,
            ) -> ::std::result::Result<::std::vec::Vec<u8>, ::std::string::String> {
                super::acloud_step(&name, &input)
            }
        }
    }
}
