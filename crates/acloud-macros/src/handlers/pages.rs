use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{
    Attribute, DeriveInput, Ident, ItemFn, ItemMod, Path, Result, Token, Visibility, parse_quote,
};

use super::wit::{self, Export};
use crate::note;
use crate::route::{self, Arguments};
use crate::shape;

const METHODS: [&str; 5] = ["get", "post", "put", "patch", "delete"];

/// `pages`, `pages(part)` or `pages(with = [people, settings])`.
pub(crate) enum Modules {
    Main(Vec<Path>),
    Part,
}

impl Parse for Modules {
    fn parse(input: ParseStream) -> Result<Self> {
        if input.is_empty() {
            return Ok(Self::Main(Vec::new()));
        }
        let name: Ident = input.parse()?;
        if name == "part" {
            return Ok(Self::Part);
        }
        if name != "with" {
            let message = "write pages, pages(part) or pages(with = [people])";
            return Err(syn::Error::new(name.span(), message));
        }
        input.parse::<Token![=]>()?;
        let list;
        syn::bracketed!(list in input);
        let parts = Punctuated::<Path, Token![,]>::parse_terminated(&list)?;
        Ok(Self::Main(parts.into_iter().collect()))
    }
}

/// The test of one address, and how many parts of it are placeholders.
fn arm(attribute: &Attribute, function: &ItemFn) -> Result<(usize, TokenStream)> {
    let arguments: Arguments = attribute.parse_args()?;
    let method = attribute.path().segments.last().map(|part| &part.ident);
    let method = method.map(ToString::to_string).unwrap_or_default();
    let method = format_ident!("{}", heck::ToUpperCamelCase::to_upper_camel_case(&*method));
    let (placeholders, values) = route::values(&arguments, function)?;
    let matcher = route::matcher(&arguments.path.value());
    let read_only = arguments.read_only;
    let called = &function.sig.ident;
    let locals: Vec<_> = (0..values.len()).map(|at| format_ident!("a{at}")).collect();
    let arm = quote! {
        {
            #matcher
            let mut values = [""; 8];
            let asked = placeholders == #placeholders
                && request.method == ::acloud::http::Method::#method;
            if asked && matches(&request.path, &mut values) {
                let values: &[&str] = &values;
                return Some(::acloud::pages::run(#read_only, || {
                    #(let #locals = #values;)*
                    #called(#(#locals),*)
                }));
            }
        }
    };
    Ok((placeholders, arm))
}

/// Records the address, so that `acloud-plugin build` can type the paths of the page.
fn address(attribute: &Attribute) -> Result<TokenStream> {
    let arguments: Arguments = attribute.parse_args()?;
    let method = attribute.path().segments.last();
    let method = method
        .map(|part| part.ident.to_string())
        .unwrap_or_default();
    Ok(note::more(&serde_json::json!({
        "kind": "page",
        "method": method,
        "path": arguments.path.value(),
    })))
}

/// The addresses of one module, tried for one number of placeholders.
fn route_function(module: &mut ItemMod) -> Result<(TokenStream, TokenStream)> {
    let marked = super::marked(module, &METHODS)?;
    let addresses = marked
        .iter()
        .map(|(attribute, _)| address(attribute))
        .collect::<Result<Vec<_>>>()?;
    let arms = marked
        .iter()
        .map(|(attribute, function)| arm(attribute, function))
        .collect::<Result<Vec<_>>>()?;
    let arms = arms.into_iter().map(|(_, arm)| arm);
    let function = quote! {
        #[allow(unused_variables, unused_mut)]
        pub(crate) fn acloud_route(
            request: &::acloud::http::Request,
            placeholders: usize,
        ) -> Option<::acloud::pages::Answer> {
            #(#arms)*
            None
        }
    };
    Ok((quote!(#(#addresses)*), function))
}

/// A part as the main module sees it: named from where the main module is.
fn beside(part: &Path) -> TokenStream {
    let first = part
        .segments
        .first()
        .map(|segment| segment.ident.to_string());
    let rooted = matches!(first.as_deref(), Some("crate" | "self" | "super"));
    if rooted || part.leading_colon.is_some() {
        quote!(#part)
    } else {
        quote!(super::#part)
    }
}

fn main_module(parts: &[Path]) -> TokenStream {
    let parts = parts.iter().map(beside);
    let export = wit::module(&Export::Page, "pages", export());
    quote! {
        fn acloud_every_route(
            request: &::acloud::http::Request,
        ) -> Option<::acloud::pages::Answer> {
            (0..=8).find_map(|placeholders| {
                acloud_route(request, placeholders)
                    #(.or_else(|| #parts::acloud_route(request, placeholders)))*
            })
        }

        fn acloud_dispatch(visit: ::acloud::pages::Visit) -> ::acloud::pages::Answer {
            ::acloud::pages::handle(visit, acloud_every_route)
        }

        #export

        #[cfg(not(target_family = "wasm"))]
        ::acloud::__private::inventory::submit! {
            ::acloud::__private::PageHandler(acloud_dispatch)
        }
    }
}

pub(crate) fn expand(modules: &Modules, mut module: ItemMod) -> Result<TokenStream> {
    let (addresses, function) = route_function(&mut module)?;
    let main = match modules {
        Modules::Main(parts) => Some(main_module(parts)),
        Modules::Part => None,
    };
    let generated = quote!(#addresses #function #main);
    match modules {
        Modules::Main(_) => super::append(module, generated),
        Modules::Part => {
            let file: syn::File = syn::parse2(generated)?;
            if matches!(module.vis, Visibility::Inherited) {
                module.vis = parse_quote!(pub(crate));
            }
            if let Some((_, items)) = &mut module.content {
                items.extend(file.items);
            }
            Ok(quote!(#module))
        }
    }
}

fn export() -> TokenStream {
    let answer = answer();
    quote! {
        impl wit::Guest for Handler {
            fn handle(visit: wit::Visit) -> wit::Answer {
                use ::acloud::http::Method;
                let method = match visit.method {
                    wit::Method::Get => Method::Get,
                    wit::Method::Post => Method::Post,
                    wit::Method::Put => Method::Put,
                    wit::Method::Patch => Method::Patch,
                    wit::Method::Delete => Method::Delete,
                };
                let files = visit.files.into_iter().map(|file| ::acloud::blobs::Blob {
                    id: file.id,
                    name: file.name,
                    media_type: file.media_type,
                    size: file.size,
                });
                answer(super::acloud_dispatch(::acloud::pages::Visit {
                    method,
                    path: visit.path,
                    query: visit.query,
                    input: visit.input,
                    files: files.collect(),
                    only: visit.only,
                    visitor: visit.visitor,
                }))
            }
        }

        #answer
    }
}

fn answer() -> TokenStream {
    let page = page();
    quote! {
        fn answer(found: ::acloud::pages::Answer) -> wit::Answer {
            use ::acloud::pages::Answer;
            match found {
                Answer::Page(screen) => wit::Answer::Page(page(screen)),
                Answer::Redirect(to) => wit::Answer::Redirect(to),
                Answer::Data(value) => wit::Answer::Data(value),
                Answer::Done => wit::Answer::Done,
                Answer::Invalid(fields) => wit::Answer::Invalid(fields),
                Answer::NotFound => wit::Answer::NotFound,
                Answer::Denied => wit::Answer::Denied,
                Answer::Failed => wit::Answer::Failed,
            }
        }

        #page
    }
}

fn page() -> TokenStream {
    quote! {
        fn page(screen: ::acloud::pages::Screen) -> wit::Page {
            use ::acloud::pages::Presentation;
            let files = screen.files.into_iter().map(|file| wit::ShownFile {
                key: file.key,
                source: match file.source {
                    ::acloud::pages::FileSource::Blob(id) => wit::FileSource::Blob(id),
                    ::acloud::pages::FileSource::File(id) => wit::FileSource::File(id),
                },
                presentation: match file.presentation {
                    Presentation::Inline => wit::Presentation::Inline,
                    Presentation::Thumbnail => wit::Presentation::Thumbnail,
                    Presentation::Download => wit::Presentation::Download,
                },
            });
            let watch = screen.watch.into_iter().map(|watch| wit::Watch {
                about: acloud::platform::types::Subject {
                    kind: watch.about.kind,
                    id: watch.about.id,
                },
                only: watch.only,
            });
            wit::Page {
                name: screen.name,
                props: screen.props,
                files: files.collect(),
                watch: watch.collect(),
            }
        }
    }
}

pub(crate) fn view(input: &DeriveInput) -> TokenStream {
    let name = &input.ident;
    let text = name.to_string();
    let (generics, types, bounds) = input.generics.split_for_impl();
    let shape = shape::record(input, true);
    quote! {
        #shape

        #[derive(::acloud::serde::Serialize)]
        #[serde(crate = "::acloud::serde")]
        #input

        impl #generics ::acloud::pages::View for #name #types #bounds {
            const NAME: &'static str = #text;
        }
    }
}
