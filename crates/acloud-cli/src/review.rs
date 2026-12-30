//! What a person reads before signing packages that another computer built.

use std::fmt::Write as _;

use acloud::events::platform;

use crate::Result;
use crate::events;
use crate::facts::Subscription;
use crate::finished::Finished;
use crate::manifest::{Capabilities, Manifest, Peers};
use crate::outgoing::Hosts;

const PLATFORM: &str = "acloud:platform/";
const PEER: &str = "plugin:";
const LONGEST: usize = 200;
const NOTHING: &str = "–";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Internet,
    Servers,
    Ports,
    Paths,
    Called,
    Keys,
    Runs,
    Rights,
    Apps,
    Assistant,
    Files,
}

const KINDS: [(Kind, &str); 11] = [
    (Kind::Internet, "Reaches on the internet"),
    (Kind::Servers, "Talks to servers an administrator enters"),
    (Kind::Ports, "Opens ports"),
    (Kind::Paths, "Answers paths of the server"),
    (Kind::Called, "Is called from outside"),
    (Kind::Keys, "Uses keys and passwords"),
    (Kind::Runs, "Runs all the time"),
    (Kind::Rights, "Rights"),
    (Kind::Apps, "Uses other apps"),
    (Kind::Assistant, "Offers the assistant"),
    (Kind::Files, "Opens files"),
];

const COLUMNS: [(Kind, &str); 4] = [
    (Kind::Internet, "Internet"),
    (Kind::Ports, "Ports"),
    (Kind::Paths, "Paths"),
    (Kind::Called, "Called from outside"),
];

type Asked = Vec<(Kind, String)>;

/// Foreign text stands in code, on one line, where it can neither link nor call anybody.
fn plain(text: &str) -> String {
    let hidden = |sign: char| {
        sign.is_control()
            || matches!(sign, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
    };
    let shown: String = text
        .chars()
        .map(|sign| match sign {
            '`' => '\'',
            '|' => '/',
            _ if hidden(sign) => ' ',
            _ => sign,
        })
        .collect();
    let line = shown.split_whitespace().collect::<Vec<_>>().join(" ");
    line.chars().take(LONGEST).collect()
}

fn hosts(found: &Hosts) -> Vec<&str> {
    match found {
        Hosts::Any(_) => vec!["any server"],
        Hosts::These(all) => all.iter().map(String::as_str).collect(),
    }
}

fn outside(manifest: &Manifest) -> Asked {
    let mut asked = Vec::new();
    let mut add = |kind, what: String| asked.push((kind, what));
    for host in &manifest.capabilities.http {
        add(Kind::Internet, host.clone());
    }
    for one in manifest.connects.values() {
        let ports: Vec<String> = one.ports.iter().map(u16::to_string).collect();
        for host in hosts(&one.hosts) {
            add(Kind::Internet, format!("{host}, port {}", ports.join(", ")));
        }
    }
    if manifest.lookups.is_some() {
        add(Kind::Internet, "names (DNS)".to_owned());
    }
    for name in manifest.servers.keys() {
        add(Kind::Servers, name.clone());
    }
    for one in &manifest.ports {
        let encryption = &one.encryption;
        add(
            Kind::Ports,
            format!("{}, encryption {encryption}", one.port),
        );
    }
    for one in &manifest.serves {
        let leads = one.redirect.as_ref().map(|to| format!(" to {to}"));
        let post = if one.post { " with POST" } else { "" };
        add(
            Kind::Paths,
            format!("{}{}{post}", one.path, leads.unwrap_or_default()),
        );
    }
    if let Some(dav) = &manifest.dav {
        add(Kind::Paths, format!("WebDAV {}", dav.compliance.join(" ")));
    }
    for (name, one) in &manifest.webhooks {
        add(
            Kind::Called,
            format!("{name}, signed with {}", one.signature.scheme),
        );
    }
    asked
}

fn inside(manifest: &Manifest, imports: &[String]) -> Asked {
    let Capabilities { scopes, http: _ } = &manifest.capabilities;
    let Peers {
        optional: _,
        listens,
    } = &manifest.peers;
    let mut asked = Vec::new();
    let mut add = |kind, what: String| asked.push((kind, what));
    for name in manifest.secrets.keys() {
        add(Kind::Keys, name.clone());
    }
    for (name, one) in &manifest.signing {
        let maker = if one.kind.is_some() {
            "made by a.cloud"
        } else {
            "entered"
        };
        add(Kind::Keys, format!("{name}, signs, {maker}"));
    }
    for one in &manifest.workers {
        add(Kind::Runs, one.name.clone());
    }
    for scope in scopes {
        add(Kind::Rights, scope.trim_start_matches(PLATFORM).to_owned());
    }
    for name in imports.iter().filter_map(|name| name.strip_prefix(PEER)) {
        add(Kind::Apps, format!("calls {name}"));
    }
    for name in listens {
        add(Kind::Apps, format!("hears {name}"));
    }
    let is_asked = |one: &&Subscription| {
        one.source != events::PLATFORM || !platform::DECISIONS.contains(&one.name.as_str())
    };
    for one in manifest.subscriptions.iter().filter(is_asked) {
        add(Kind::Apps, format!("hears {} {}", one.source, one.name));
    }
    for one in &manifest.tools {
        add(Kind::Assistant, format!("{} ({})", one.name, one.access));
    }
    for one in &manifest.opens {
        let how = if one.write { "changes" } else { "reads" };
        add(Kind::Files, format!("{how} {}", one.extensions.join(" ")));
    }
    for one in &manifest.reads_all {
        let kinds = one.kinds.join(" ");
        add(Kind::Files, format!("asks to read every file of {kinds}"));
    }
    asked
}

/// A new field of the manifest does not compile until somebody decided whether it is a right.
fn asked(manifest: &Manifest, imports: &[String]) -> Asked {
    let Manifest {
        id: _,
        name: _,
        version: _,
        description: _,
        author: _,
        min_acloud: _,
        category: _,
        icon: _,
        video: _,
        runtime: _,
        entry: _,
        package_files: _,
        capabilities: _,
        config: _,
        database: _,
        names: _,
        summaries: _,
        descriptions: _,
        screenshots: _,
        changelog: _,
        resources: _,
        events: _,
        subscriptions: _,
        jobs: _,
        ports: _,
        workers: _,
        peers: _,
        secrets: _,
        signing: _,
        servers: _,
        connects: _,
        lookups: _,
        webhooks: _,
        notifications: _,
        tools: _,
        opens: _,
        creates: _,
        begins: _,
        reads_all: _,
        serves: _,
        dav: _,
    } = manifest;
    let mut all = outside(manifest);
    all.extend(inside(manifest, imports));
    all.iter_mut().for_each(|(_, what)| *what = plain(what));
    all
}

fn of_kind(asked: &Asked, kind: Kind) -> Option<String> {
    let found: Vec<String> = asked
        .iter()
        .filter(|(one, _)| *one == kind)
        .map(|(_, what)| format!("`{what}`"))
        .collect();
    (!found.is_empty()).then(|| found.join(" "))
}

fn list(asked: &Asked) -> String {
    let lines = KINDS.iter().filter_map(|(kind, title)| {
        let found = of_kind(asked, *kind)?;
        Some(format!("- **{title}:** {found}\n"))
    });
    lines.collect()
}

struct Reviewed<'a> {
    now: &'a Finished,
    asked: Asked,
    before: Option<(&'a Finished, Asked)>,
}

impl<'a> Reviewed<'a> {
    fn new(now: &'a Finished, before: Option<&'a Finished>) -> Result<Self> {
        let read = |one: &Finished| Ok::<_, crate::Failure>(asked(&one.manifest, &one.imports()?));
        Ok(Self {
            asked: read(now)?,
            before: before
                .map(|one| Ok::<_, crate::Failure>((one, read(one)?)))
                .transpose()?,
            now,
        })
    }

    fn missing_in<'b>(all: &'b Asked, other: &Asked) -> Asked
    where
        'a: 'b,
    {
        let found = all.iter().filter(|one| !other.contains(one));
        found.cloned().collect()
    }

    fn row(&self) -> String {
        let manifest = &self.now.manifest;
        let version = self
            .before
            .as_ref()
            .map(|(one, _)| one.manifest.version.as_str());
        let more = match &self.before {
            None => format!("{} (first version)", self.asked.len()),
            Some((_, had)) => match Self::missing_in(&self.asked, had).len() {
                0 => "0".to_owned(),
                count => format!("**{count}**"),
            },
        };
        let cells =
            COLUMNS.map(|(kind, _)| of_kind(&self.asked, kind).unwrap_or(NOTHING.to_owned()));
        format!(
            "| {} | {} | {} | {more} | {} |\n",
            manifest.id,
            version.unwrap_or(NOTHING),
            manifest.version,
            cells.join(" | ")
        )
    }

    fn news(&self) -> String {
        let last = self
            .before
            .as_ref()
            .map(|(one, _)| one.manifest.version.as_str());
        let changes = self.now.manifest.changelog.iter();
        let shown = changes
            .take_while(|change| Some(change.version.as_str()) != last)
            .take(if last.is_some() { usize::MAX } else { 1 });
        let mut text = String::new();
        for change in shown {
            for entry in change.entries.get("en").into_iter().flatten() {
                let _ = writeln!(text, "- {} `{}`", plain(&change.version), plain(entry));
            }
        }
        text
    }

    fn section(&self) -> String {
        let manifest = &self.now.manifest;
        let mut text = format!("## {} {}\n\n", manifest.id, manifest.version);
        if let Some((_, had)) = &self.before {
            let new = Self::missing_in(&self.asked, had);
            let gone = Self::missing_in(had, &self.asked);
            if new.is_empty() {
                text.push_str("It asks for nothing new.\n\n");
            } else {
                let _ = write!(
                    text,
                    "**It asks for more than before:**\n\n{}\n",
                    list(&new)
                );
            }
            if !gone.is_empty() {
                let _ = write!(text, "No longer asked for:\n\n{}\n", list(&gone));
            }
            let all = list(&self.asked);
            let _ = write!(
                text,
                "<details><summary>Everything it asks for</summary>\n\n{all}\n</details>\n\n"
            );
        } else {
            let _ = writeln!(text, "{}", list(&self.asked));
        }
        let _ = write!(text, "What it says is new:\n\n{}\n", self.news());
        let size = self.now.bytes.len().div_ceil(1024);
        let _ = writeln!(
            text,
            "Needs a.cloud {}, {size} KiB, SHA-256 `{}`\n",
            plain(&manifest.min_acloud),
            self.now.sha256()
        );
        text
    }
}

/// One table over all packages, then everything about each.
pub fn text(packages: &[Finished], before: &[Finished]) -> Result<String> {
    let reviewed = packages
        .iter()
        .map(|now| {
            let last = before.iter().find(|one| one.manifest.id == now.manifest.id);
            Reviewed::new(now, last)
        })
        .collect::<Result<Vec<_>>>()?;
    let titles = COLUMNS.map(|(_, title)| title).join(" | ");
    let rows: String = reviewed.iter().map(Reviewed::row).collect();
    let sections: String = reviewed.iter().map(Reviewed::section).collect();
    let line = "| --- ".repeat(COLUMNS.len() + 4);
    Ok(format!(
        "| App | Before | Now | New rights | {titles} |\n{line}|\n{rows}\n{sections}"
    ))
}

#[cfg(test)]
mod tests {
    use super::plain;

    #[test]
    fn foreign_text_cannot_leave_its_place() {
        for (text, expected) in [
            ("a`b", "a'b"),
            ("one\n\n# two", "one # two"),
            ("a | b", "a / b"),
            ("x\u{202e}y\u{200b}z", "x y z"),
        ] {
            assert_eq!(plain(text), expected);
        }
        assert_eq!(plain(&"a".repeat(999)).len(), super::LONGEST);
    }
}
