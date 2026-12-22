use proc_macro2::TokenStream;
use quote::quote;
use syn::DeriveInput;

pub(crate) fn expand(input: &DeriveInput) -> TokenStream {
    quote! {
        #[derive(::acloud::serde::Serialize, ::acloud::serde::Deserialize)]
        #[serde(crate = "::acloud::serde")]
        #input
    }
}
