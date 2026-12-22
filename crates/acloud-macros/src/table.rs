mod columns;
mod emit;
mod statements;

use proc_macro2::TokenStream;
use syn::{DeriveInput, Result};

pub(crate) fn expand(input: &DeriveInput) -> Result<TokenStream> {
    let table = columns::read(input)?;
    Ok(emit::expand(input, &table))
}
