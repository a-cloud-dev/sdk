//! The functions a plugin offers to others, and whether a change breaks callers.

mod compare;

use wit_component::WitPrinter;
use wit_parser::{PackageId, Resolve};

use crate::{Result, build, messages};

pub use compare::check;

/// The description of the offered functions and its version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offered {
    pub text: String,
    pub version: String,
}

fn package_of(resolve: &Resolve, plugin: &str) -> Option<PackageId> {
    resolve
        .packages
        .iter()
        .find(|(_, package)| package.name.namespace == "plugin" && package.name.name == plugin)
        .map(|(id, _)| id)
}

fn print(resolve: &Resolve, package: PackageId) -> Result<String> {
    let mut printer = WitPrinter::default();
    printer
        .print(resolve, package, &[])
        .map_err(messages::unreadable_build)?;
    Ok(printer.output.to_string())
}

/// What a built plugin offers, if anything.
pub fn offered(component: &[u8], plugin: &str) -> Result<Option<Offered>> {
    let (resolve, _) = build::decoded(component)?;
    let Some(package) = package_of(&resolve, plugin) else {
        return Ok(None);
    };
    let version = resolve.packages[package]
        .name
        .version
        .as_ref()
        .map(ToString::to_string)
        .ok_or_else(|| messages::unreadable_build("no version"))?;
    Ok(Some(Offered {
        text: print(&resolve, package)?,
        version,
    }))
}
