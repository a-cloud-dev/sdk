use proc_macro2::TokenStream;
use quote::quote;
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Error, Field, Fields, Lit, LitStr, Result, Type};

use crate::{note, types};

struct Setting<'a> {
    field: &'a Field,
    kind: &'static str,
    default: Option<Lit>,
}

fn kind(ty: &Type) -> Result<&'static str> {
    let inner = types::optional(ty).unwrap_or(ty);
    match types::name(inner).as_deref() {
        Some("String") => Ok("text"),
        Some("i64") => Ok("integer"),
        Some("bool") => Ok("boolean"),
        _ => Err(Error::new(
            ty.span(),
            "a setting is a String, i64, bool, or Option of these",
        )),
    }
}

fn default_of(field: &Field, kind: &str) -> Result<Option<Lit>> {
    let mut found = None;
    for attribute in &field.attrs {
        if !attribute.path().is_ident("setting") {
            continue;
        }
        attribute.parse_nested_meta(|meta| {
            if !meta.path.is_ident("default") {
                return Err(meta.error("only #[setting(default = ...)] exists"));
            }
            found = Some(meta.value()?.parse::<Lit>()?);
            Ok(())
        })?;
    }
    let fits = matches!(
        (kind, &found),
        (_, None)
            | ("text", Some(Lit::Str(_)))
            | ("integer", Some(Lit::Int(_)))
            | ("boolean", Some(Lit::Bool(_)))
    );
    if !fits {
        let message = format!("the default of this setting must be a {kind} value");
        return Err(Error::new(found.span(), message));
    }
    Ok(found)
}

fn declared(input: &DeriveInput) -> Result<Vec<Setting<'_>>> {
    let message = "Settings goes on a struct with named fields";
    let Data::Struct(data) = &input.data else {
        return Err(Error::new(input.span(), message));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(Error::new(input.span(), message));
    };
    fields
        .named
        .iter()
        .map(|field| {
            let kind = kind(&field.ty)?;
            Ok(Setting {
                field,
                kind,
                default: default_of(field, kind)?,
            })
        })
        .collect()
}

fn written(default: &Lit) -> String {
    match default {
        Lit::Str(text) => text.value(),
        Lit::Int(number) => number.base10_digits().to_owned(),
        Lit::Bool(flag) => flag.value.to_string(),
        _ => String::new(),
    }
}

pub(crate) fn expand(input: &DeriveInput) -> Result<TokenStream> {
    let settings = declared(input)?;
    let name = &input.ident;
    let mut reads = Vec::new();
    let mut notes = Vec::new();
    for setting in settings {
        let field = &setting.field.ident;
        let ty = &setting.field.ty;
        let text = field.as_ref().map(ToString::to_string).unwrap_or_default();
        let key = LitStr::new(&text, field.span());
        let default = match &setting.default {
            Some(Lit::Str(value)) => quote!(Some(::std::string::String::from(#value).into())),
            Some(value) => quote!(Some(#value.into())),
            None => quote!(None),
        };
        reads.push(quote!(#field: ::acloud::settings::read::<#ty>(#key, #default)?));
        notes.push(note::record(&serde_json::json!({
            "kind": "setting",
            "name": text,
            "type": setting.kind,
            "default": setting.default.as_ref().map(written),
            "required": setting.default.is_none() && types::optional(ty).is_none(),
        })));
    }
    Ok(quote! {
        impl ::acloud::settings::Settings for #name {
            #[track_caller]
            fn load() -> ::acloud::Result<Self> {
                Ok(Self { #(#reads),* })
            }
        }

        const _: () = { #(#notes)* };
    })
}
