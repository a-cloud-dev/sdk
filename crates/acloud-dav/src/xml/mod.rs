mod tree;
mod write;

pub use tree::{Element, parse};
pub use write::{close, escape_into, int_element, open, raw_element, text_element};
