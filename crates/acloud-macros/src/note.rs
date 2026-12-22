use proc_macro2::TokenStream;
use quote::quote;
use serde_json::Value;

const MARK: char = '\u{1}';

/// Records a fact about the plugin in the built file, for the `acloud` command.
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
