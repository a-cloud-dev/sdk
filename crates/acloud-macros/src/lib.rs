//! Macros of the `acloud` crate. Use them through `acloud`.

mod data;
mod export;
mod note;
mod route;
mod settings;
mod table;
mod types;

use proc_macro::TokenStream;
use syn::parse_macro_input;

fn output(result: syn::Result<proc_macro2::TokenStream>) -> TokenStream {
    result.unwrap_or_else(syn::Error::into_compile_error).into()
}

macro_rules! route_attribute {
    ($(#[$doc:meta])* $name:ident, $method:literal) => {
        $(#[$doc])*
        ///
        /// `#[get("/notes/{id}")]` passes the part `{id}` to the argument `id`.
        /// Add `read_only` to refuse every change: `#[get("/notes", read_only)]`.
        #[proc_macro_attribute]
        pub fn $name(arguments: TokenStream, item: TokenStream) -> TokenStream {
            let arguments = parse_macro_input!(arguments as route::Arguments);
            let function = parse_macro_input!(item as syn::ItemFn);
            output(route::expand($method, &arguments, &function))
        }
    };
}

route_attribute!(
    /// A route that answers GET requests.
    get, "Get"
);
route_attribute!(
    /// A route that answers POST requests.
    post, "Post"
);
route_attribute!(
    /// A route that answers PUT requests.
    put, "Put"
);
route_attribute!(
    /// A route that answers PATCH requests.
    patch, "Patch"
);
route_attribute!(
    /// A route that answers DELETE requests.
    delete, "Delete"
);

/// Makes a struct a table of the plugin and adds `New<Name>` for new rows.
#[proc_macro_derive(Table, attributes(table, unique, index, references))]
pub fn table(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as syn::DeriveInput);
    output(table::expand(&input))
}

/// Declares settings an administrator can change.
#[proc_macro_derive(Settings, attributes(setting))]
pub fn settings(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as syn::DeriveInput);
    output(settings::expand(&input))
}

/// Lets a struct or enum be read from and written to JSON.
#[proc_macro_attribute]
pub fn data(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as syn::DeriveInput);
    output(Ok(data::expand(&input)))
}

/// Offers the public functions of a module to other plugins.
///
/// `#[export(version = "1.1.0")]` sets the version other plugins see.
#[proc_macro_attribute]
pub fn export(arguments: TokenStream, item: TokenStream) -> TokenStream {
    let arguments = parse_macro_input!(arguments as export::Arguments);
    let module = parse_macro_input!(item as syn::ItemMod);
    output(export::expand(&arguments, module))
}
