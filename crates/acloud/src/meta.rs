use crate::Result;
use crate::http::{Method, Request, Response};

/// How many placeholders one path can have.
pub const MAX_PLACEHOLDERS: usize = 8;

/// The placeholders of a matched path, in the order they stand in it.
pub type Found<'p> = [&'p str; MAX_PLACEHOLDERS];

pub struct Route {
    pub method: Method,
    /// How many parts of the path are placeholders. Fewer wins.
    pub placeholders: usize,
    /// Tells whether a path is this route's and picks out its placeholders.
    pub matches: for<'p> fn(&'p str, &mut Found<'p>) -> bool,
    pub read_only: bool,
    pub handler: fn(&Request, &[&str]) -> Result<Response>,
}

inventory::collect!(Route);

/// The handlers of a plugin, found by local tests.
#[cfg(not(target_family = "wasm"))]
mod local {
    use crate::Timestamp;
    use crate::collections::Alarm;
    use crate::events::Delivery;
    use crate::http::Response;
    use crate::pages::{Answer, Visit};
    use crate::search::Batch;
    use crate::serve::Served;
    use crate::shell::AgendaEntry;
    use crate::tools::Outcome;

    /// `None` if the handler does not take this one.
    pub struct EventHandler(pub fn(&Delivery) -> Option<Result<(), String>>);
    pub struct AlarmHandler(pub fn(Alarm) -> Result<(), String>);
    pub struct JobHandler(pub fn(&str, &str, u32) -> Option<Result<(), String>>);
    /// `None` if the plugin has no webhook of this name.
    pub type WebhookCall = fn(&str, &str, &[u8]) -> Option<Result<(), String>>;
    pub struct WebhookHandler(pub WebhookCall);
    pub struct PageHandler(pub fn(Visit) -> Answer);
    /// The name of an event the plugin publishes.
    pub struct DeclaredEvent(pub &'static str);
    /// The name of a job of the plugin.
    pub struct DeclaredJob(pub &'static str);
    pub struct DeclaredResource {
        pub name: &'static str,
        pub actions: &'static [&'static str],
        pub live: Option<LiveRoom>,
    }
    #[derive(Clone, Copy)]
    pub enum LiveRoom {
        /// The actions that let someone read and write in the live room.
        Shares(&'static str, &'static str),
        /// The rights come from a guard.
        Guarded,
    }
    /// `None` if the plugin has no tool of this name in this module.
    pub struct ToolHandler(pub fn(&str, &str) -> Option<crate::Result<Outcome>>);
    pub struct SearchHandler(pub fn(Option<String>, u32) -> Result<Batch, String>);
    /// What a running part answers with: its ports and its steps.
    pub struct ServiceHandler {
        pub open: crate::service::Open,
        pub ports: &'static [(&'static str, u16, &'static str)],
        pub step: fn(&str, &[u8]) -> Result<Vec<u8>, String>,
    }
    pub struct ServeHandler(pub fn(Served) -> Response);
    pub struct ShellHandler {
        pub badge: fn() -> Result<u32, String>,
        pub agenda: fn(Timestamp, Timestamp, u32) -> Result<Vec<AgendaEntry>, String>,
    }

    inventory::collect!(AlarmHandler);
    inventory::collect!(DeclaredEvent);
    inventory::collect!(DeclaredJob);
    inventory::collect!(DeclaredResource);
    inventory::collect!(EventHandler);
    inventory::collect!(JobHandler);
    inventory::collect!(PageHandler);
    inventory::collect!(SearchHandler);
    inventory::collect!(ServiceHandler);
    inventory::collect!(ServeHandler);
    inventory::collect!(ShellHandler);
    inventory::collect!(ToolHandler);
    inventory::collect!(WebhookHandler);
}

#[cfg(not(target_family = "wasm"))]
pub use local::{
    AlarmHandler, DeclaredEvent, DeclaredJob, DeclaredResource, EventHandler, JobHandler, LiveRoom,
    PageHandler, SearchHandler, ServeHandler, ServiceHandler, ShellHandler, ToolHandler,
    WebhookHandler,
};
