mod convert;
mod interface;
mod model;

use proc_macro2::TokenStream;
use syn::parse::{Parse, ParseStream};
use syn::{Error, Ident, ItemMod, LitStr, Result, Token};

pub(crate) struct Arguments {
    pub(crate) version: String,
}

impl Parse for Arguments {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut version = "1.0.0".to_owned();
        if !input.is_empty() {
            let name: Ident = input.parse()?;
            if name != "version" {
                return Err(Error::new(name.span(), "only `version = \"1.0.0\"` exists"));
            }
            input.parse::<Token![=]>()?;
            let written: LitStr = input.parse()?;
            version = written.value();
            let is_version = version.split('.').count() == 3
                && version.split('.').all(|part| part.parse::<u64>().is_ok());
            if !is_version {
                return Err(Error::new(written.span(), "a version looks like 1.0.0"));
            }
        }
        Ok(Self { version })
    }
}

pub(crate) fn expand(arguments: &Arguments, mut module: ItemMod) -> Result<TokenStream> {
    let plugin = std::env::var("CARGO_PKG_NAME").unwrap_or_default();
    let api = model::read(&module)?;
    let generated = convert::expand(&plugin, &arguments.version, &api);
    if let Some((_, items)) = &mut module.content {
        items.push(syn::parse2(generated)?);
    }
    Ok(quote::quote!(#[allow(clippy::module_inception)] #module))
}
