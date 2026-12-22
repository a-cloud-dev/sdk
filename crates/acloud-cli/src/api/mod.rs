//! The functions a plugin offers to others.

use wit_component::WitPrinter;
use wit_parser::{PackageId, Resolve};

use crate::{Result, build, messages};

/// The description of the offered functions and its version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offered {
    pub text: String,
    pub version: String,
}

fn print(resolve: &Resolve, package: PackageId) -> Result<String> {
    let mut printer = WitPrinter::default();
    printer
        .print(resolve, package, &[])
        .map_err(messages::unreadable_build)?;
    Ok(printer.output.to_string())
}

/// What a built plugin offers, the newest version first. More than one when
/// it keeps an old version beside a new one.
pub fn offered(component: &[u8], plugin: &str) -> Result<Vec<Offered>> {
    let (resolve, _) = build::decoded(component)?;
    let mut found: Vec<_> = resolve
        .packages
        .iter()
        .filter(|(_, p)| p.name.namespace == "plugin" && p.name.name == plugin)
        .map(|(id, package)| {
            let version = package.name.version.clone();
            let version = version.ok_or_else(|| messages::unreadable_build("no version"))?;
            Ok((version, print(&resolve, id)?))
        })
        .collect::<Result<_>>()?;
    found.sort_by(|a, b| b.0.cmp(&a.0));
    Ok(found
        .into_iter()
        .map(|(version, text)| Offered {
            text,
            version: version.to_string(),
        })
        .collect())
}
