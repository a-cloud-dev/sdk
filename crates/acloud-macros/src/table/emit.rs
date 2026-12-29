use heck::ToShoutySnakeCase;
use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::{DeriveInput, Ident};

use super::columns::{Column, Parsed, Role};
use super::statements::{self, Statements};
use crate::note;

pub(super) fn expand(input: &DeriveInput, table: &Parsed) -> TokenStream {
    let new_row = new_row(input, table);
    let implementation = implementation(input, table);
    let constants = constants(input, table);
    let serialize = serialize(input, table);
    let note = note::record(&fact(table));
    quote! {
        #new_row
        #implementation
        #constants
        #serialize
        const _: () = { #note };
    }
}

fn data<'t>(table: &'t Parsed) -> impl Iterator<Item = &'t Column<'t>> {
    table.columns.iter().filter(|c| c.role == Role::Data)
}

fn new_name(input: &DeriveInput) -> Ident {
    format_ident!("New{}", input.ident)
}

fn new_row(input: &DeriveInput, table: &Parsed) -> TokenStream {
    let name = new_name(input);
    let visibility = &input.vis;
    let fields = data(table).map(|column| {
        let (ident, ty, vis) = (column.ident, &column.field.ty, &column.field.vis);
        let default = (column.kind == "bool" || column.nullable).then(|| quote!(#[serde(default)]));
        quote!(#default #vis #ident: #ty)
    });
    let doc = format!("A new row of [`{}`].", input.ident);
    quote! {
        #[doc = #doc]
        #[derive(::acloud::serde::Deserialize)]
        #[serde(crate = "::acloud::serde")]
        #visibility struct #name {
            #(#fields),*
        }

        impl ::std::convert::From<::acloud::http::Json<#name>> for #name {
            fn from(body: ::acloud::http::Json<#name>) -> Self {
                body.0
            }
        }
    }
}

fn parameters(table: &Parsed, new: &Ident) -> TokenStream {
    let count = data(table).count();
    let moved = data(table).map(|c| {
        let ident = c.ident;
        quote!(::acloud::Field::into_value(#new.#ident))
    });
    let copied = data(table).map(|c| {
        let ident = c.ident;
        quote!(::acloud::Field::into_value(::std::clone::Clone::clone(&self.#ident)))
    });
    let version = table
        .columns
        .iter()
        .find(|c| c.role == Role::Version)
        .map(|c| c.ident);
    let version = version.map(|ident| quote!(::acloud::Field::into_value(self.#ident)));
    let extra = usize::from(version.is_some());
    let key = quote!(::acloud::Field::into_value(self.id));
    let (updated, seen) = (count + 1 + extra, 1 + extra);
    let version = version.into_iter().collect::<Vec<_>>();
    quote! {
        type Inserted = [::acloud::Value; #count];
        type Updated = [::acloud::Value; #updated];
        type Seen = [::acloud::Value; #seen];

        #[allow(unused_variables)]
        fn new_values(#new: Self::New) -> Self::Inserted {
            [#(#moved),*]
        }

        fn update_values(&self) -> Self::Updated {
            [#(#copied,)* #key #(, #version)*]
        }

        fn seen_values(&self) -> Self::Seen {
            [#key #(, #version)*]
        }
    }
}

fn texts(table: &Parsed) -> TokenStream {
    let Statements {
        insert,
        find,
        update,
        delete,
        delete_unchanged,
        select,
        count,
    } = statements::of(table);
    quote! {
        const INSERT: &'static str = #insert;
        const FIND: &'static str = #find;
        const UPDATE: &'static str = #update;
        const DELETE: &'static str = #delete;
        const DELETE_UNCHANGED: &'static str = #delete_unchanged;
        const SELECT: &'static str = #select;
        const COUNT: &'static str = #count;
    }
}

fn implementation(input: &DeriveInput, table: &Parsed) -> TokenStream {
    let name = &input.ident;
    let new = new_name(input);
    let table_name = &table.name;
    let columns = table.columns.iter().map(|c| &c.name);
    let from_row = from_row(table);
    let texts = texts(table);
    let parameters = parameters(table, &Ident::new("new", Span::call_site()));
    quote! {
        impl ::acloud::db::Table for #name {
            const NAME: &'static str = #table_name;
            const COLUMNS: &'static [&'static str] = &[#(#columns),*];
            const PLUGIN: &'static str = env!("CARGO_PKG_NAME");
            #texts
            type New = #new;
            #parameters

            #from_row

            fn key(&self) -> ::acloud::Id {
                self.id
            }
        }
    }
}

/// Reads a row, the columns in the order of the statement.
fn from_row(table: &Parsed) -> TokenStream {
    let idents = table.columns.iter().map(|c| c.ident);
    quote! {
        fn from_row(row: Vec<::acloud::Value>) -> Option<Self> {
            let mut row = row.into_iter();
            Some(Self {
                #(#idents: ::acloud::Field::from_value(row.next()?)?),*
            })
        }
    }
}

fn constants(input: &DeriveInput, table: &Parsed) -> TokenStream {
    let name = &input.ident;
    let visibility = &input.vis;
    let constants = table.columns.iter().map(|column| {
        let constant = Ident::new(&column.name.to_shouty_snake_case(), Span::call_site());
        let text = &column.name;
        let ty = &column.field.ty;
        let value = crate::types::optional(ty).unwrap_or(ty);
        let stored = if column.nullable {
            quote!(#ty)
        } else {
            quote!(#value)
        };
        quote! {
            #visibility const #constant: ::acloud::db::Column<#name, #stored> =
                ::acloud::db::Column::new(#text);
        }
    });
    quote! {
        #[allow(dead_code)]
        impl #name {
            #(#constants)*
        }
    }
}

fn serialize(input: &DeriveInput, table: &Parsed) -> TokenStream {
    let name = &input.ident;
    let text = name.to_string();
    let count = table.columns.len();
    let fields = table.columns.iter().map(|column| {
        let (ident, key) = (column.ident, &column.name);
        quote!(out.serialize_field(#key, &self.#ident)?;)
    });
    quote! {
        impl ::acloud::serde::Serialize for #name {
            fn serialize<S: ::acloud::serde::Serializer>(
                &self,
                serializer: S,
            ) -> ::std::result::Result<S::Ok, S::Error> {
                use ::acloud::serde::ser::SerializeStruct as _;
                let mut out = serializer.serialize_struct(#text, #count)?;
                #(#fields)*
                out.end()
            }
        }
    }
}

fn fact(table: &Parsed) -> serde_json::Value {
    let columns: Vec<serde_json::Value> = table
        .columns
        .iter()
        .filter(|c| c.role != Role::Key)
        .map(|column| {
            serde_json::json!({
                "name": column.name,
                "type": column.kind,
                "nullable": column.nullable,
                "unique": column.unique,
                "index": column.index,
                "references": column.references,
                "on_delete": column.on_delete,
                "person": column.person,
            })
        })
        .collect();
    let named = |list: &[Vec<Ident>]| -> Vec<Vec<String>> {
        list.iter()
            .map(|columns| columns.iter().map(Ident::to_string).collect())
            .collect()
    };
    serde_json::json!({
        "kind": "table",
        "name": table.name,
        "columns": columns,
        "unique": named(&table.together.unique),
        "index": named(&table.together.index),
    })
}
