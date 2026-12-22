use proc_macro2::TokenStream;
use quote::quote;
use syn::DeriveInput;

use crate::shape;

pub(crate) fn expand(input: &DeriveInput) -> TokenStream {
    let shape = shape::record(input, false);
    quote! {
        #shape

        #[derive(::acloud::serde::Serialize, ::acloud::serde::Deserialize)]
        #[serde(crate = "::acloud::serde")]
        #input
    }
}
