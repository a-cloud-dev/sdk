//! The export of one handler, generated in the crate of the plugin.

use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};

const TYPES: &str = include_str!("../../../../wit/platform/types.wit");
const COLLECTIONS: &str = include_str!("../../../../wit/platform/collections.wit");
const EVENTS: &str = include_str!("../../../../wit/platform/events.wit");
const JOBS: &str = include_str!("../../../../wit/platform/jobs.wit");
const SEARCH: &str = include_str!("../../../../wit/platform/search.wit");
const SHELL: &str = include_str!("../../../../wit/shell/shell.wit");
const WEBHOOKS: &str = include_str!("../../../../wit/platform/webhooks.wit");
const SERVICE: &str = include_str!("../../../../wit/service/service.wit");
const TOOLS: &str = include_str!("../../../../wit/platform/assistant-tools.wit");
const SERVE: &str = include_str!("../../../../wit/serve/handler.wit");
const PAGE: &str = include_str!("../../../../wit/page/page.wit");

pub(super) enum Export {
    Alarm,
    Events,
    Jobs,
    Search,
    Service,
    Serve,
    Page,
    Shell,
    Tools,
    Webhooks,
}

fn body(file: &str) -> &str {
    file.split_once(';').map_or(file, |(_, body)| body)
}

/// Each handler needs a world of its own name: the bindings are kept under it.
fn description(name: &str, exports: &[String], packages: &[(&str, &[&str])]) -> String {
    let packages: String = packages
        .iter()
        .map(|(package, sources)| {
            let bodies: String = sources.iter().map(|source| body(source)).collect();
            format!("package acloud:{package}@1.0.0 {{ {bodies} }}\n")
        })
        .collect();
    let exports: String = exports
        .iter()
        .map(|export| format!("export {export}@1.0.0; "))
        .collect();
    format!(
        "package acloud:sdk-{name}@1.0.0;\n\
         world {name} {{ {exports}}}\n{packages}"
    )
}

/// A module holding the bindings, with `body` implementing the export.
pub(super) fn module(export: &Export, name: &str, body: TokenStream) -> TokenStream {
    let types: (&str, &[&str]) = ("platform", &[TYPES]);
    let (interface, package, packages): (&str, &str, Vec<(&str, &[&str])>) = match export {
        Export::Alarm => (
            "alarm-handler",
            "platform",
            vec![("platform", &[TYPES, COLLECTIONS])],
        ),
        Export::Events => (
            "event-handler",
            "platform",
            vec![("platform", &[TYPES, EVENTS])],
        ),
        Export::Jobs => (
            "job-handler",
            "platform",
            vec![("platform", &[TYPES, JOBS])],
        ),
        Export::Webhooks => (
            "webhook-handler",
            "platform",
            vec![("platform", &[TYPES, WEBHOOKS])],
        ),
        Export::Search => (
            "search-source",
            "platform",
            vec![("platform", &[TYPES, SEARCH])],
        ),
        Export::Tools => ("assistant-tools", "platform", vec![("platform", &[TOOLS])]),
        Export::Serve => ("handler", "serve", vec![types, ("serve", &[SERVE])]),
        Export::Page => ("handler", "page", vec![types, ("page", &[PAGE])]),
        Export::Service => ("part", "service", vec![("service", &[SERVICE])]),
        Export::Shell => ("contributions", "shell", vec![types, ("shell", &[SHELL])]),
    };
    let mut exports = vec![format!("acloud:{package}/{interface}")];
    if matches!(export, Export::Service) {
        exports.push("acloud:service/steps".to_owned());
    }
    let text = description(name, &exports, &packages);
    let world = format!("acloud:sdk-{name}/{name}@1.0.0");
    let interface = Ident::new(&interface.replace('-', "_"), proc_macro2::Span::call_site());
    let package = format_ident!("{package}");
    let name = format_ident!("acloud_{name}_export");
    quote! {
        #[cfg(target_family = "wasm")]
        #[doc(hidden)]
        #[allow(unsafe_code)]
        mod #name {
            ::acloud::wit_bindgen::generate!({
                inline: #text,
                world: #world,
                runtime_path: "::acloud::wit_bindgen::rt",
                generate_all,
            });

            use exports::acloud::#package::#interface as wit;

            struct Handler;

            #body

            export!(Handler);
        }
    }
}
