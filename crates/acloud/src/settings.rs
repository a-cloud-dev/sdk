//! Values an administrator sets. Declare them with `#[derive(Settings)]`.

use std::panic::Location;

use crate::host::{self, SettingValue};
use crate::{Error, Result};

/// The settings of a plugin.
pub trait Settings: Sized {
    /// Reads all of them.
    fn load() -> Result<Self>;
}

/// A type a setting can have.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be a setting",
    note = "use String, i64, bool, or Option of these"
)]
pub trait SettingType: Sized {
    #[doc(hidden)]
    fn from_setting(found: Option<SettingValue>) -> Option<Self>;
}

macro_rules! setting_types {
    ($($type:ty => $case:ident),*) => {$(
        impl SettingType for $type {
            fn from_setting(found: Option<SettingValue>) -> Option<Self> {
                match found {
                    Some(SettingValue::$case(value)) => Some(value),
                    _ => None,
                }
            }
        }

        impl SettingType for Option<$type> {
            fn from_setting(found: Option<SettingValue>) -> Option<Self> {
                Some(<$type>::from_setting(found))
            }
        }
    )*};
}

setting_types!(String => Text, i64 => Integer, bool => Boolean);

#[doc(hidden)]
#[track_caller]
pub fn read<T: SettingType>(name: &str, default: Option<T>) -> Result<T> {
    let location = Location::caller();
    let found = host::setting(name).map_err(|fault| Error::from_fault(fault, location))?;
    let value = match found {
        Some(found) => T::from_setting(Some(found)),
        None => default.or_else(|| T::from_setting(None)),
    };
    value.ok_or_else(|| Error::invalid(format!("the setting {name} is not set")))
}

/// The public address of this cloud as it is set now, `https://cloud.example.com`,
/// without a slash at the end. The administrator can change it: what must never
/// change, such as a name other servers know, belongs into a table of your own.
#[track_caller]
pub fn cloud_address() -> Result<String> {
    let location = Location::caller();
    host::address().map_err(|fault| Error::from_fault(fault, location))
}
