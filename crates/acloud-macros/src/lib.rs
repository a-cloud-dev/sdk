//! Macros of the `acloud` crate. Use them through `acloud`.

mod data;
mod event;
mod export;
mod fields;
mod handlers;
mod note;
mod peer;
mod resource;
mod route;
mod settings;
mod shape;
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
///
/// A field with the id of a person says what becomes of the row when they are gone for
/// good: `#[person(goes)]` or `#[person(stays)]`.
#[proc_macro_derive(Table, attributes(table, unique, index, references, person))]
pub fn table(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as syn::DeriveInput);
    output(table::expand(&input))
}

/// Calls another plugin: `acloud::app!(calendar);` is the module `calendar`
/// with its functions and events, as pinned in `deps/` by
/// `acloud-plugin add calendar`. With `acloud::app!(contacts, optional)` the
/// plugin also works without the other one.
#[proc_macro]
pub fn app(item: TokenStream) -> TokenStream {
    let arguments = parse_macro_input!(item as peer::Arguments);
    output(peer::expand(&arguments))
}

/// Declares a kind of thing that can be shared, and what can be done with it:
/// `#[acloud::resource("view", "edit", "share")] struct Note;`. The kind is the
/// name of the struct, or of its table. `Note::item(id)` is one of them.
///
/// With `live(read = "view", write = "edit")` several people work on one of them
/// at once: who may view follows, who may edit writes.
#[proc_macro_attribute]
pub fn resource(arguments: TokenStream, item: TokenStream) -> TokenStream {
    let arguments = parse_macro_input!(arguments as resource::Arguments);
    let input = parse_macro_input!(item as syn::DeriveInput);
    output(resource::expand(&arguments, &input))
}

/// Some columns of a table. A query with `only::<...>()` reads just these.
#[proc_macro_derive(Fields, attributes(fields))]
pub fn fields(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as syn::DeriveInput);
    output(fields::expand(&input))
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

/// Declares an event this plugin publishes, with one sentence about it:
///
/// ```ignore
/// /// A work item was created or changed.
/// #[event]
/// pub const ITEM_CHANGED: Event<Item>;
/// ```
///
/// The sentence can also be written in the attribute, for code without
/// comments: `#[event("A work item was created or changed.")]`.
///
/// `ITEM_CHANGED.publish(&item)` publishes it. Its name for others is
/// `item-changed`, and it is about the table in `Event<..>`. The sentence is
/// English; other languages go into the attribute:
/// `#[event(de = "Eine Aufgabe wurde angelegt oder geändert.")]`.
#[proc_macro_attribute]
pub fn event(arguments: TokenStream, item: TokenStream) -> TokenStream {
    let said = parse_macro_input!(arguments as event::Said);
    let declared = parse_macro_input!(item as event::Declared);
    output(event::expand(said, &declared))
}

/// Functions that hear events. Mark each with the event it hears:
/// `#[on(projects::ITEM_CHANGED)]`.
#[proc_macro_attribute]
pub fn events(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    let module = parse_macro_input!(item as syn::ItemMod);
    output(handlers::events(module))
}

/// Work that runs later. Mark each function with `#[job]`. One that also runs on
/// its own takes nothing and is marked `#[job(every = "1h")]` or
/// `#[job(daily = "03:00")]`.
#[proc_macro_attribute]
pub fn jobs(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    let module = parse_macro_input!(item as syn::ItemMod);
    output(handlers::jobs(module))
}

/// What other services report. Mark each function with `#[webhook]`, named like
/// its `[webhooks.<name>]` in `plugin.toml`; it takes what the address is about
/// and the JSON that was sent, or with `#[webhook(raw)]` the bytes.
#[proc_macro_attribute]
pub fn webhooks(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    let module = parse_macro_input!(item as syn::ItemMod);
    output(handlers::webhooks(module))
}

/// What assistants may do for a person. Mark each function with
/// `#[tool(read, about = "...")]` or `#[tool(write, about = "...")]`; it returns
/// `Result<String>` or `Result<acloud::tools::Outcome>`.
///
/// The name of the function is the name of the tool and its arguments are the
/// input. A tool that only reads cannot change anything.
#[proc_macro_attribute]
pub fn tools(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    let module = parse_macro_input!(item as syn::ItemMod);
    output(handlers::tools(module))
}

/// Page handlers. Mark each with `#[get("/")]`, `#[post("/notes")]` and so on;
/// each returns `Result<acloud::pages::Answer>`.
///
/// Handlers can be spread over modules next to each other: mark the others
/// `#[pages(part)]` and name them once with `#[pages(with = [people])]`. A part
/// may live in a file of its own: `mod people;` with a part called `routes` in
/// it is named as `people::routes`.
#[proc_macro_attribute]
pub fn pages(arguments: TokenStream, item: TokenStream) -> TokenStream {
    let modules = parse_macro_input!(arguments as handlers::Modules);
    let module = parse_macro_input!(item as syn::ItemMod);
    output(handlers::pages(&modules, module))
}

/// The properties of a view: the name of the struct is the name of the view.
#[proc_macro_attribute]
pub fn view(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as syn::DeriveInput);
    output(Ok(handlers::view(&input)))
}

/// The function the server reads all search entries with.
#[proc_macro_attribute]
pub fn search_source(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    let function = parse_macro_input!(item as syn::ItemFn);
    output(handlers::search_source(&function))
}

/// A part of the plugin that keeps running and holds connections. Mark the
/// function of a port with `#[port(7500, secure)]` and each function that needs
/// data with `#[step]`. See `acloud::service`.
#[proc_macro_attribute]
pub fn service(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    let module = parse_macro_input!(item as syn::ItemMod);
    output(handlers::service(module))
}

/// The function that answers the paths of the manifest's `[[serves]]`, with any
/// method: `fn dav(request: acloud::serve::Served) -> Result<Response>`.
#[proc_macro_attribute]
pub fn serve(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    let function = parse_macro_input!(item as syn::ItemFn);
    output(handlers::serve(&function))
}

fn outside(item: TokenStream, message: &str) -> TokenStream {
    let function = parse_macro_input!(item as syn::ItemFn);
    let error = syn::Error::new(function.sig.ident.span(), message);
    output(Err(error))
}

/// Marks a function of a module marked `#[acloud::events]`.
#[proc_macro_attribute]
pub fn on(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    outside(
        item,
        "put this function into a module marked #[acloud::events]",
    )
}

/// Marks the function of a port in a module marked `#[acloud::service]`:
/// `#[port(7500, secure)]` encrypts from the start, `#[port(7500, secure_later)]`
/// lets the connection switch, `#[port(7500, plain)]` never encrypts.
#[proc_macro_attribute]
pub fn port(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    outside(
        item,
        "put this function into a module marked #[acloud::service]",
    )
}

/// Marks a function in a module marked `#[acloud::service]` that runs without a
/// connection: `#[worker]`, or `#[worker(8)]` for eight at the same time.
#[proc_macro_attribute]
pub fn worker(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    outside(
        item,
        "put this function into a module marked #[acloud::service]",
    )
}

/// Marks a function of a module marked `#[acloud::service]` that runs like a
/// request, with the database and everything else.
#[proc_macro_attribute]
pub fn step(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    outside(
        item,
        "put this function into a module marked #[acloud::service]",
    )
}

/// Marks a function of a module marked `#[acloud::jobs]`.
#[proc_macro_attribute]
pub fn job(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    outside(
        item,
        "put this function into a module marked #[acloud::jobs]",
    )
}

/// A number for the navigation and lines for the home page. Mark the functions
/// with `#[badge]` and `#[agenda]`.
#[proc_macro_attribute]
pub fn shell(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    let module = parse_macro_input!(item as syn::ItemMod);
    output(handlers::shell(module))
}

/// Marks the function of a module marked `#[acloud::shell]` that counts what
/// waits for the person.
#[proc_macro_attribute]
pub fn badge(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    outside(
        item,
        "put this function into a module marked #[acloud::shell]",
    )
}

/// Marks the function of a module marked `#[acloud::shell]` that lists what is
/// on in a span of time.
#[proc_macro_attribute]
pub fn agenda(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    outside(
        item,
        "put this function into a module marked #[acloud::shell]",
    )
}
