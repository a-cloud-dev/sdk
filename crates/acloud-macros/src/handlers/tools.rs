use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::meta::ParseNestedMeta;
use syn::{
    Attribute, Error, FnArg, GenericArgument, Ident, ItemFn, ItemMod, LitStr, Pat, PathArguments,
    Result, Type,
};

use super::wit::{self, Export};
use crate::note;

const MAX_NAME: usize = 40;
const MAX_LISTED: usize = 64;
const MAX_ABOUT: usize = 300;

/// `read, about = "..."` or `write, about(en = "...", de = "...")`.
struct Declared {
    read_only: bool,
    about: Vec<(String, String)>,
}

fn text(meta: &ParseNestedMeta) -> Result<String> {
    let text: LitStr = meta.value()?.parse()?;
    let fits = !text.value().trim().is_empty() && text.value().chars().count() <= MAX_ABOUT;
    if !fits || text.value().chars().any(char::is_control) {
        let message = "say in one line of at most 300 characters what the tool does";
        return Err(Error::new(text.span(), message));
    }
    Ok(text.value())
}

fn about(meta: &ParseNestedMeta, found: &mut Vec<(String, String)>) -> Result<()> {
    if meta.input.peek(syn::Token![=]) {
        found.push(("en".to_owned(), text(meta)?));
        return Ok(());
    }
    meta.parse_nested_meta(|language| {
        let code = language.path.get_ident().map(ToString::to_string);
        let code = code.filter(|code| code.len() == 2);
        let code = code.ok_or_else(|| language.error("a language is two letters"))?;
        found.push((code, text(&language)?));
        Ok(())
    })
}

fn declared(attribute: &Attribute) -> Result<Declared> {
    let mut access = None;
    let mut texts = Vec::new();
    attribute.parse_nested_meta(|meta| {
        if meta.path.is_ident("read") || meta.path.is_ident("write") {
            access = Some(meta.path.is_ident("read"));
            Ok(())
        } else if meta.path.is_ident("about") {
            about(&meta, &mut texts)
        } else {
            Err(meta.error("write read or write, and about = \"...\""))
        }
    })?;
    let Some(read_only) = access else {
        return Err(Error::new_spanned(attribute, "say read or write"));
    };
    if !texts.iter().any(|(language, _)| language == "en") {
        let message = "say what the tool does: about = \"...\"";
        return Err(Error::new_spanned(attribute, message));
    }
    Ok(Declared {
        read_only,
        about: texts,
    })
}

/// The type inside `Option<..>` or `Vec<..>`.
fn inside<'t>(kind: &'t Type, wrapper: &str) -> Option<&'t Type> {
    let Type::Path(path) = kind else { return None };
    let last = path
        .path
        .segments
        .last()
        .filter(|last| last.ident == wrapper)?;
    let PathArguments::AngleBracketed(arguments) = &last.arguments else {
        return None;
    };
    arguments.args.iter().find_map(|argument| match argument {
        GenericArgument::Type(kind) => Some(kind),
        _ => None,
    })
}

/// The schema of one value, as parts to be joined.
fn schema(kind: &Type) -> Vec<TokenStream> {
    if let Some(optional) = inside(kind, "Option") {
        return schema(optional);
    }
    if let Some(item) = inside(kind, "Vec") {
        let mut parts = vec![quote!("{\"type\":\"array\",\"items\":")];
        parts.extend(schema(item));
        parts.push(quote!("}"));
        return parts;
    }
    vec![quote!(<#kind as ::acloud::tools::Argument>::SCHEMA)]
}

fn arguments(function: &ItemFn) -> Result<Vec<(Ident, Type)>> {
    let named = |argument: &FnArg| {
        if let FnArg::Typed(typed) = argument
            && let Pat::Ident(pattern) = &*typed.pat
        {
            return Ok((pattern.ident.clone(), (*typed.ty).clone()));
        }
        let message = "give every value of a tool a name of its own";
        Err(Error::new_spanned(argument, message))
    };
    function.sig.inputs.iter().map(named).collect()
}

fn name_of(function: &ItemFn) -> Result<String> {
    let name = function.sig.ident.to_string();
    let plugin = std::env::var("CARGO_PKG_NAME").unwrap_or_default();
    let is_plain = name
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    if !is_plain || name.len() > MAX_NAME || plugin.len() + 1 + name.len() > MAX_LISTED {
        let message = "a tool name is a-z, 0-9 and _, at most 40 long and 64 with the plugin name";
        return Err(Error::new(function.sig.ident.span(), message));
    }
    Ok(name)
}

/// Records the tool, so that `acloud-plugin build` can list it with its schema.
fn record(name: &str, declared: &Declared, inputs: &[(Ident, Type)]) -> TokenStream {
    let about: serde_json::Map<String, serde_json::Value> = declared
        .about
        .iter()
        .map(|(language, text)| (language.clone(), text.clone().into()))
        .collect();
    let access = if declared.read_only { "read" } else { "write" };
    let head = serde_json::json!({
        "kind": "tool", "name": name, "access": access, "about": about,
    })
    .to_string();
    let head = format!(
        "{}{},\"input\":{{\"type\":\"object\",\"additionalProperties\":false,\"properties\":{{",
        note::start(),
        &head[..head.len() - 1],
    );
    let mut parts = vec![quote!(#head)];
    for (at, (input, kind)) in inputs.iter().enumerate() {
        let comma = if at == 0 { "" } else { "," };
        let key = format!("{comma}\"{input}\":");
        parts.push(quote!(#key));
        parts.extend(schema(kind));
    }
    let required: Vec<String> = inputs
        .iter()
        .filter(|(_, kind)| inside(kind, "Option").is_none())
        .map(|(input, _)| input.to_string())
        .collect();
    let required = serde_json::Value::from(required);
    let tail = format!("}},\"required\":{required}}}}}{}", note::end());
    parts.push(quote!(#tail));
    note::joined(&parts)
}

/// The arm that reads the values of one tool and calls it.
fn arm(
    name: &str,
    declared: &Declared,
    function: &ItemFn,
    inputs: &[(Ident, Type)],
) -> TokenStream {
    let called = &function.sig.ident;
    let read_only = declared.read_only;
    let names = inputs.iter().map(|(input, _)| input.to_string());
    let locals: Vec<_> = (0..inputs.len()).map(|at| format_ident!("a{at}")).collect();
    let takes = inputs.iter().zip(&locals).map(|((input, kind), local)| {
        let text = input.to_string();
        let optional = inside(kind, "Option").is_some();
        quote!(let #local: #kind = values.take(#text, #optional)?;)
    });
    quote! {
        #name => Some(::acloud::tools::Input::read(input, &[#(#names),*]).and_then(
            #[allow(unused_variables, unused_mut)]
            |mut values| {
                #(#takes)*
                ::acloud::tools::run(#read_only, || #called(#(#locals),*))
            },
        )),
    }
}

fn parse(attribute: Attribute, function: &ItemFn) -> Result<(TokenStream, TokenStream)> {
    let declared = declared(&attribute)?;
    let name = name_of(function)?;
    let inputs = arguments(function)?;
    let record = record(&name, &declared, &inputs);
    Ok((record, arm(&name, &declared, function, &inputs)))
}

pub(crate) fn expand(mut module: ItemMod) -> Result<TokenStream> {
    let marked = super::marked(&mut module, &["tool"])?;
    let parsed = marked
        .into_iter()
        .map(|(attribute, function)| parse(attribute, &function))
        .collect::<Result<Vec<_>>>()?;
    let (records, arms): (Vec<_>, Vec<_>) = parsed.into_iter().unzip();
    let export = wit::module(&Export::Tools, "tools", export());
    let generated = quote! {
        #(#records)*

        fn acloud_tool(
            name: &str,
            input: &str,
        ) -> Option<::acloud::Result<::acloud::tools::Outcome>> {
            match name {
                #(#arms)*
                _ => None,
            }
        }

        #export

        #[cfg(not(target_family = "wasm"))]
        ::acloud::__private::inventory::submit! {
            ::acloud::__private::ToolHandler(acloud_tool)
        }
    };
    super::append(module, generated)
}

fn export() -> TokenStream {
    quote! {
        impl wit::Guest for Handler {
            fn call(
                name: ::std::string::String,
                input: ::std::string::String,
            ) -> ::std::result::Result<wit::Outcome, wit::ToolError> {
                use ::acloud::ErrorKind;
                let outcome = super::acloud_tool(&name, &input)
                    .unwrap_or_else(|| Err(::acloud::tools::unknown()));
                match outcome {
                    Ok(found) => Ok(wit::Outcome {
                        text: found.text,
                        data: found.data.map(|data| data.to_string()),
                    }),
                    Err(error) => Err(match error.kind() {
                        ErrorKind::Invalid => wit::ToolError::Invalid(error.message().to_owned()),
                        ErrorKind::Denied => wit::ToolError::Denied,
                        ErrorKind::NotFound => wit::ToolError::NotFound,
                        _ => wit::ToolError::Failed(error.message().to_owned()),
                    }),
                }
            }
        }
    }
}
