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
