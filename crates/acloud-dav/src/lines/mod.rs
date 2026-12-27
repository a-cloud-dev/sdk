//! The line format iCalendar and vCard share: folded lines of a name,
//! parameters and a value, in parts between `BEGIN` and `END`. A line that was
//! not changed is written back byte for byte.

mod fault;
mod line;
mod node;

pub use fault::{Fault, Parsed};
pub use line::{Logical, Prop, escape, unescape, unfold};
pub use node::{Item, MAX_DEPTH, Node, parse};
