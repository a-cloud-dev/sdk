//! `#[event("A work item changed.", de = "...")] pub const ITEM_CHANGED: Event<Item>;`

use std::collections::BTreeMap;

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{
    Attribute, Error, Expr, ExprLit, Ident, Lit, LitStr, Meta, Result, Token, Type, Visibility,
};

use crate::note;

/// The most a server takes, in bytes.
const MAX_TEXT: usize = 500;

/// What the attribute says: the English sentence, which a comment above the
/// event can say instead, then other languages: `de = "..."`.
pub(crate) struct Said {
    english: Option<String>,
    translations: BTreeMap<String, String>,
}

struct Translation(Ident, LitStr);

impl Parse for Translation {
    fn parse(input: ParseStream) -> Result<Self> {
        let language = input.parse()?;
        input.parse::<Token![=]>()?;
        Ok(Self(language, input.parse()?))
    }
}

impl Parse for Said {
    fn parse(input: ParseStream) -> Result<Self> {
        let english = if input.peek(LitStr) {
            let said: LitStr = input.parse()?;
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
            Some(said.value())
        } else {
            None
        };
        let mut found = BTreeMap::new();
        for Translation(language, text) in
            Punctuated::<Translation, Token![,]>::parse_terminated(input)?
        {
            let code = language.to_string();
            if code == "en" {
                let message = "the English sentence comes first and has no name: \
                               #[event(\"A note was added.\")]";
                return Err(Error::new(language.span(), message));
            }
            if code.len() != 2 {
                return Err(Error::new(language.span(), "a language is two letters"));
            }
            let sentence = text.value();
            if sentence.chars().any(char::is_control) {
                return Err(Error::new(text.span(), "write the sentence in one line"));
            }
            require_fits(&sentence, text.span())?;
            if found.insert(code, sentence).is_some() {
                return Err(Error::new(
                    language.span(),
                    "one sentence for each language",
                ));
            }
        }
        Ok(Self {
            english,
            translations: found,
        })
    }
}

fn require_fits(sentence: &str, place: proc_macro2::Span) -> Result<()> {
    if sentence.trim().is_empty() || sentence.len() > MAX_TEXT {
        let message = "say in one sentence of at most 500 bytes what happened";
        return Err(Error::new(place, message));
    }
    if sentence.contains(['{', '}']) {
        let message = "nothing fills a gap in this sentence: leave out { and }";
        return Err(Error::new(place, message));
    }
    Ok(())
}

pub(crate) struct Declared {
    attributes: Vec<Attribute>,
    visibility: Visibility,
    name: Ident,
    kind: Type,
}

impl Parse for Declared {
    fn parse(input: ParseStream) -> Result<Self> {
        let attributes = input.call(Attribute::parse_outer)?;
        let visibility = input.parse()?;
        input.parse::<Token![const]>()?;
        let name = input.parse()?;
        input.parse::<Token![:]>()?;
        let kind = input.parse()?;
        if input.peek(Token![=]) {
            return Err(input.error("leave out the value: #[event] gives the constant its value"));
        }
        input.parse::<Token![;]>()?;
        Ok(Self {
            attributes,
            visibility,
            name,
            kind,
        })
    }
}

fn line(attribute: &Attribute) -> Option<String> {
    let Meta::NameValue(found) = &attribute.meta else {
        return None;
    };
    match &found.value {
        Expr::Lit(ExprLit {
            lit: Lit::Str(text),
            ..
        }) if found.path.is_ident("doc") => Some(text.value()),
        _ => None,
    }
}

fn sentence(said: Option<String>, declared: &Declared) -> Result<String> {
    let lines = said.map_or_else(
        || declared.attributes.iter().filter_map(line).collect(),
        |said| vec![said],
    );
    let words: Vec<&str> = lines.iter().flat_map(|l| l.split_whitespace()).collect();
    if words.is_empty() {
        let message = "say in one sentence what happened: \
                       #[event(\"A work item was created or changed.\")]";
        return Err(Error::new(declared.name.span(), message));
    }
    let sentence = words.join(" ");
    require_fits(&sentence, declared.name.span())?;
    Ok(sentence)
}

fn event_name(name: &Ident) -> Result<String> {
    let text = name.to_string();
    let is_constant = text.starts_with(|c: char| c.is_ascii_uppercase())
        && text
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
    if !is_constant || text.len() > 64 {
        let message = "name the event like a constant: ITEM_CHANGED";
        return Err(Error::new(name.span(), message));
    }
    Ok(text.to_ascii_lowercase().replace('_', "-"))
}

pub(crate) fn expand(said: Said, declared: &Declared) -> Result<TokenStream> {
    let english = ("en".to_owned(), sentence(said.english, declared)?);
    let texts: BTreeMap<String, String> = said.translations.into_iter().chain([english]).collect();
    let text = serde_json::json!(texts);
    let name = event_name(&declared.name)?;
    let Declared {
        attributes,
        visibility,
        name: constant,
        kind,
    } = declared;
    let start = format!(
        r#"{}{{"kind":"event","name":"{name}","text":{text},"subject":""#,
        note::start()
    );
    let end = format!(r#""}}{}"#, note::end());
    let fact = note::joined(&[quote!(#start), quote!(#constant.kind()), quote!(#end)]);
    Ok(quote! {
        #(#attributes)*
        #visibility const #constant: #kind =
            <#kind>::declared(env!("CARGO_PKG_NAME"), #name);

        #[cfg(not(target_family = "wasm"))]
        ::acloud::__private::inventory::submit! {
            ::acloud::__private::DeclaredEvent(#name)
        }

        #fact
    })
}
