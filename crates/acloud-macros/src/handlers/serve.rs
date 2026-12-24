use proc_macro2::TokenStream;
use quote::quote;
use syn::{ItemFn, Result};

use super::wit::{self, Export};

pub(crate) fn expand(function: &ItemFn) -> Result<TokenStream> {
    let called = &function.sig.ident;
    let export = wit::module(&Export::Serve, "serve", export(called));
    Ok(quote! {
        #function

        #export

        #[cfg(not(target_family = "wasm"))]
        ::acloud::__private::inventory::submit! {
            ::acloud::__private::ServeHandler(|request| ::acloud::serve::handle(request, #called))
        }
    })
}

fn export(called: &syn::Ident) -> TokenStream {
    quote! {
        impl wit::Guest for Handler {
            fn handle(request: wit::Request) -> wit::Response {
                let (body, upload) = match request.body {
                    wit::Content::Text(text) => (text.into_bytes(), None),
                    wit::Content::Bytes(bytes) => (bytes, None),
                    wit::Content::Blob(found) => (
                        ::std::vec::Vec::new(),
                        Some(::acloud::blobs::Blob::handed(
                            found.id,
                            found.name,
                            found.media_type,
                            found.size,
                        )),
                    ),
                };
                let headers = request.headers.into_iter().map(|header| (header.name, header.value));
                let answer = ::acloud::serve::handle(
                    ::acloud::serve::Served::handed(
                        request.method,
                        request.path,
                        request.query,
                        headers.collect(),
                        (body, upload),
                    ),
                    super::#called,
                );
                let headers = answer
                    .headers
                    .into_iter()
                    .map(|(name, value)| wit::Header { name, value })
                    .collect();
                let body = match (answer.blob, ::std::string::String::from_utf8(answer.body)) {
                    (Some(id), _) => wit::AnswerBody::Blob(id),
                    (None, Ok(text)) => wit::AnswerBody::Text(text),
                    (None, Err(raw)) => wit::AnswerBody::Bytes(raw.into_bytes()),
                };
                wit::Response {
                    status: answer.status,
                    headers,
                    body,
                }
            }
        }
    }
}
