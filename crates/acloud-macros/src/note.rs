use proc_macro2::TokenStream;
use quote::quote;
use serde_json::Value;

const MARK: char = '\u{1}';

/// Records a fact about the plugin in the built file, for the `acloud-plugin` command.
/// It is data only, nothing runs for it.
pub(crate) fn record(fact: &Value) -> TokenStream {
    marked("acloud:", fact)
}

/// A fact of a newer kind, kept apart so that an older command skips it.
pub(crate) fn more(fact: &Value) -> TokenStream {
    marked("acloud-more:", fact)
}

fn marked(mark: &str, fact: &Value) -> TokenStream {
    let text = format!("{MARK}{mark}{fact}{MARK}");
    quote! {
        const _: () = {
            #[used]
            static FACT: &str = #text;
        };
    }
}

/// Like [`more`], for a fact with parts that are constants of other crates. A
/// part is the text of a JSON string that needs no escaping, or a whole stretch
/// of the record.
pub(crate) fn joined(parts: &[TokenStream]) -> TokenStream {
    quote! {
        const _: () = {
            const PARTS: &[&str] = &[#(#parts),*];
            #[used]
            static FACT: [u8; ::acloud::__private::length(PARTS)] =
                ::acloud::__private::joined(PARTS);
        };
    }
}

/// How a record of a newer kind starts.
pub(crate) fn start() -> String {
    format!("{MARK}acloud-more:")
}

/// How every record ends.
pub(crate) fn end() -> String {
    MARK.to_string()
}
