use proc_macro2::TokenStream;
use quote::quote;
use serde_json::Value;

const MARK: char = '\u{1}';

/// Records a fact about the plugin in the built file, for the `acloud` command.
/// It is data only, nothing runs for it.
pub(crate) fn record(fact: &Value) -> TokenStream {
    let text = format!("{MARK}acloud:{fact}{MARK}");
    quote! {
        const _: () = {
            #[used]
            static FACT: &str = #text;
        };
    }
}
