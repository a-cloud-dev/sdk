//! Log lines an operator can read. Do not put personal data or secrets in them.
//!
//! `acloud::log::info!("note {id} created")` works like `println!`. There are
//! also `debug!`, `warn!` and `error!`.

use std::cell::Cell;
use std::fmt::Arguments;

use crate::host;
pub use crate::host::Level;
pub use crate::{__debug as debug, __error as error, __info as info, __warn as warn};

/// Writes a line with fields.
pub fn write(level: Level, message: &str, fields: &[(&str, &str)]) {
    match PLACE.get() {
        Some(write) => write(level, message, fields),
        None => host::log(level, message, fields),
    }
}

pub(crate) type Write = fn(Level, &str, &[(&str, &str)]);

thread_local! {
    /// Where lines go while the running part works. Known only there, so that a
    /// plugin without such a part asks for nothing of it.
    static PLACE: Cell<Option<Write>> = const { Cell::new(None) };
}

/// Sends lines elsewhere. Returns where they went before.
pub(crate) fn redirect(place: Option<Write>) -> Option<Write> {
    PLACE.replace(place)
}

#[doc(hidden)]
pub fn line(level: Level, text: Arguments<'_>) {
    match text.as_str() {
        Some(message) => write(level, message, &[]),
        None => write(level, &text.to_string(), &[]),
    }
}

#[doc(hidden)]
#[macro_export]
macro_rules! __debug {
    ($($text:tt)+) => {
        $crate::log::line($crate::log::Level::Debug, ::core::format_args!($($text)+))
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __info {
    ($($text:tt)+) => {
        $crate::log::line($crate::log::Level::Info, ::core::format_args!($($text)+))
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __warn {
    ($($text:tt)+) => {
        $crate::log::line($crate::log::Level::Warn, ::core::format_args!($($text)+))
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __error {
    ($($text:tt)+) => {
        $crate::log::line($crate::log::Level::Error, ::core::format_args!($($text)+))
    };
}
