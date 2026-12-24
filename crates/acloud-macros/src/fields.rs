use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Error, Field, Fields, Path, Result};

pub(crate) fn expand(input: &DeriveInput) -> Result<TokenStream> {
    let table = table(input)?;
    let fields = named(input)?;
    let name = &input.ident;
    let checks = checks(name, &table, &fields);
    let idents: Vec<_> = fields.iter().filter_map(|f| f.ident.as_ref()).collect();
    let columns = idents.iter().map(|ident| ident.unraw().to_string());
    Ok(quote! {
        #checks

        impl ::acloud::db::Fields<#table> for #name {
            fn select_statement() -> ::std::borrow::Cow<'static, str> {
                ::acloud::db::narrowed(
                    &[#(#columns),*],
                    <#table as ::acloud::db::Table>::SELECT,
                )
            }

            fn selected_from_row(row: Vec<::acloud::Value>) -> Option<Self> {
                let mut row = row.into_iter();
                Some(Self {
                    #(#idents: ::acloud::Field::from_value(row.next()?)?),*
                })
            }
        }
    })
}

fn table(input: &DeriveInput) -> Result<Path> {
    let attribute = input
        .attrs
        .iter()
        .find(|attribute| attribute.path().is_ident("fields"));
    match attribute {
        Some(attribute) => attribute.parse_args(),
        None => Err(Error::new(
            input.ident.span(),
            "say whose fields these are: #[fields(Event)]",
        )),
    }
}

fn named(input: &DeriveInput) -> Result<Vec<&Field>> {
    match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) if !fields.named.is_empty() => Ok(fields.named.iter().collect()),
            _ => Err(wanted(input)),
        },
        _ => Err(wanted(input)),
    }
}

fn wanted(input: &DeriveInput) -> Error {
    Error::new(input.ident.span(), "needs a struct with named fields")
}

/// Fails to compile for a field the table has not, or has with another type.
fn checks(name: &syn::Ident, table: &Path, fields: &[&Field]) -> TokenStream {
    let markers = fields.iter().filter_map(|field| field.ident.as_ref());
    let checks = fields.iter().filter_map(|field| {
        let ident = field.ident.as_ref()?;
        let ty = &field.ty;
        let row = format_ident!("row", span = ident.span());
        Some(quote_spanned! {ty.span()=>
            stored_as::<_, #ty, #ident>(|#row: #table| #row.#ident);
        })
    });
    let module = format_ident!("_", span = name.span());
    quote! {
        #[allow(non_camel_case_types)]
        const #module: () = {
            #(struct #markers;)*

            fn stored_as<Stored, Wanted, Column>(_: fn(#table) -> Stored)
            where
                Stored: ::acloud::db::StoredAs<Wanted, #table, Column>,
            {
            }

            fn check() {
                #(#checks)*
            }
        };
    }
}
