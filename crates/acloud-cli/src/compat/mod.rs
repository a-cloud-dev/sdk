//! Whether a new version still works for the plugins built against the released
//! one, and which version it needs if not.

mod diff;
pub mod fix;
mod shape;
mod snapshot;
pub mod version;

use semver::Version;

use crate::messages::compat as messages;
use crate::{Result, events};
use shape::Interface;

pub use snapshot::{Snapshot, write_interfaces};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At {
    /// The version of a `#[acloud::export]` module.
    Interface,
    /// The version of the plugin in Cargo.toml.
    Plugin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    Breaks,
    Adds,
    WentBack,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Problem {
    pub at: At,
    pub why: Why,
    pub released: Version,
    pub current: Version,
    pub proposed: Version,
    pub changes: Vec<String>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub problems: Vec<Problem>,
    /// Allowed, but worth knowing.
    pub notes: Vec<String>,
}

fn same_line(old: &Interface, new: &Interface) -> Option<Problem> {
    let problem = |why, proposed, changes| Problem {
        at: At::Interface,
        why,
        released: old.version.clone(),
        current: new.version.clone(),
        proposed,
        changes,
    };
    if new.version < old.version {
        return Some(problem(Why::WentBack, old.version.clone(), Vec::new()));
    }
    let broken = diff::breaking(old, new);
    if !broken.is_empty() {
        let next = version::next_breaking(&old.version);
        return Some(problem(Why::Breaks, next, broken));
    }
    let added = diff::added(old, new);
    let needs_raise = !added.is_empty() && new.version == old.version;
    needs_raise.then(|| problem(Why::Adds, version::next_addition(&old.version), added))
}

fn line_dropped(old: &Interface, now: &[Interface], plugin: &Version, report: &mut Report) {
    let newest = now.iter().map(|found| &found.version).max();
    match newest {
        Some(newest) if *newest > old.version => report.notes.push(format!(
            "version {} is no longer offered: plugins built against it stop working. To \
             keep them, leave a module with that version beside the new one.",
            old.version
        )),
        Some(newest) => report.problems.push(Problem {
            at: At::Interface,
            why: Why::WentBack,
            released: old.version.clone(),
            current: newest.clone(),
            proposed: old.version.clone(),
            changes: Vec::new(),
        }),
        None if version::line(plugin) > version::line(&old.version) => {}
        None => report.problems.push(Problem {
            at: At::Plugin,
            why: Why::Breaks,
            released: old.version.clone(),
            current: plugin.clone(),
            proposed: version::next_breaking(&old.version),
            changes: vec!["every offered function was removed".to_owned()],
        }),
    }
}

fn interfaces(old: &[Interface], now: &[Interface], plugin: &Version, report: &mut Report) {
    for before in old {
        let line = version::line(&before.version);
        match now.iter().find(|n| version::line(&n.version) == line) {
            Some(new) => report.problems.extend(same_line(before, new)),
            None => line_dropped(before, now, plugin, report),
        }
    }
}

fn heard(
    released: &events::Description,
    now: &Snapshot,
    plugin: &Version,
    report: &mut Report,
) -> Result<()> {
    let before: Version = released.version.parse().map_err(messages::bad_version)?;
    let found = now.events.as_ref().map_or(&[][..], |d| d.events.as_slice());
    let broken = events::lost(&released.events, found);
    if !broken.is_empty() && version::fits(&before, plugin) {
        report.problems.push(Problem {
            at: At::Plugin,
            why: Why::Breaks,
            proposed: version::next_breaking(&before),
            released: before,
            current: plugin.clone(),
            changes: broken,
        });
    }
    Ok(())
}

pub fn compare(released: &Snapshot, now: &Snapshot, plugin: &str) -> Result<Report> {
    let plugin: Version = plugin.parse().map_err(messages::bad_version)?;
    let read = |texts: &[String]| {
        texts
            .iter()
            .map(|text| shape::parse(text))
            .collect::<Result<Vec<_>>>()
    };
    let mut report = Report::default();
    interfaces(
        &read(&released.interfaces)?,
        &read(&now.interfaces)?,
        &plugin,
        &mut report,
    );
    if let Some(events) = &released.events {
        heard(events, now, &plugin, &mut report)?;
    }
    Ok(report)
}

/// Fails with every problem of the report and what to do about them.
pub fn require(report: &Report) -> Result<()> {
    if report.problems.is_empty() {
        Ok(())
    } else {
        Err(messages::incompatible(&report.problems))
    }
}

#[cfg(test)]
mod tests;
