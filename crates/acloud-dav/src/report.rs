use std::collections::HashMap;

use acloud::http::Response;

use crate::entry::Entry;
use crate::multistatus::Multistatus;
use crate::plan::Plan;
use crate::refusal::{Answer, Refusal};
use crate::server::Call;
use crate::tree::Tree;
use crate::{Name, path};

const TOKEN: &str = "http://sabre.io/ns/sync/";
const AT_ONCE: usize = 900;
const NAMED_AT_ONCE: usize = 200;
const TOGETHER: u64 = 400 * 1024;

pub(crate) fn token(place: &str) -> String {
    format!("{TOKEN}{place}")
}

/// What [`Tree::changes`] found.
#[derive(Debug)]
pub struct Changes {
    pub changed: Vec<Entry>,
    /// The names of files that are gone.
    pub gone: Vec<String>,
    /// Where the next round starts.
    pub token: String,
    /// Whether there is more than was asked for.
    pub more: bool,
}

/// Fetches what entries left for later and writes them into the answer.
struct Writer<'c, 'a> {
    call: &'c Call<'a>,
    plan: &'c Plan,
    out: Multistatus,
}

impl Writer<'_, '_> {
    fn write(&mut self, tree: &dyn Values, folder: &[&str], entries: Vec<Entry>) -> Answer<()> {
        let mut entries = entries.into_iter().peekable();
        while entries.peek().is_some() {
            let mut size = 0;
            let mut some = Vec::new();
            while let Some(entry) = entries.next_if(|entry| {
                some.len() < AT_ONCE && (some.is_empty() || size + entry.size <= TOGETHER)
            }) {
                size += if self.is_wanting(&entry) {
                    entry.size
                } else {
                    0
                };
                some.push(entry);
            }
            self.fill(tree, folder, &mut some)?;
            let prefix = self.call.address(folder);
            for entry in &some {
                let mut href = prefix.clone();
                path::encode(&mut href, &entry.name);
                if entry.is_folder {
                    href.push('/');
                }
                self.out.push(self.plan, &href, entry);
                self.out.flush()?;
            }
        }
        Ok(())
    }

    fn is_wanting(&self, entry: &Entry) -> bool {
        entry.later.iter().any(|name| self.plan.wants(*name))
    }

    fn fill(&self, tree: &dyn Values, folder: &[&str], entries: &mut [Entry]) -> Answer<()> {
        let mut asked: Vec<Name> = Vec::new();
        let mut names = Vec::new();
        for entry in entries.iter().filter(|entry| self.is_wanting(entry)) {
            names.push(entry.name.as_str());
            for name in &entry.later {
                if self.plan.wants(*name) && !asked.contains(name) {
                    asked.push(*name);
                }
            }
        }
        if names.is_empty() {
            return Ok(());
        }
        let found = tree.values_of(folder, &names, &asked)?;
        let places: HashMap<String, usize> = entries
            .iter()
            .enumerate()
            .map(|(place, entry)| (entry.name.clone(), place))
            .collect();
        for (of, name, value) in found {
            if let Some(place) = places.get(&of) {
                entries[*place].props.push((name, value));
            }
        }
        Ok(())
    }
}

type Found = Vec<(String, Name, crate::Value)>;

/// [`Tree::values`] without the rest of the tree.
pub(crate) trait Values {
    fn values_of(&self, folder: &[&str], names: &[&str], asked: &[Name]) -> Answer<Found>;
}

impl<T: Tree> Values for T {
    fn values_of(&self, folder: &[&str], names: &[&str], asked: &[Name]) -> Answer<Found> {
        self.values(folder, names, asked)
    }
}

/// Where a report puts what it found.
pub struct Results<'c, 'a> {
    writer: Writer<'c, 'a>,
    tree: &'c dyn Values,
    folder: Vec<String>,
}

impl std::fmt::Debug for Results<'_, '_> {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("Results")
            .field("folder", &self.folder)
            .finish_non_exhaustive()
    }
}

impl Results<'_, '_> {
    /// Whether the program asked for this property.
    pub fn wants(&self, name: Name) -> bool {
        self.writer.plan.wants(name)
    }

    pub fn push(&mut self, entries: Vec<Entry>) -> Answer<()> {
        let folder: Vec<&str> = self.folder.iter().map(String::as_str).collect();
        self.writer.write(self.tree, &folder, entries)
    }

    /// Says that there was more than the program wanted.
    pub fn cut_short(&mut self) {
        let folder: Vec<&str> = self.folder.iter().map(String::as_str).collect();
        let href = self.writer.call.address(&folder);
        self.writer.out.cut_short(&href);
    }
}

/// The `nresults` of a `limit`, in any namespace.
fn limit(root: &crate::xml::Element) -> Option<usize> {
    let limit = root.children.iter().find(|child| child.name == "limit")?;
    let number = limit
        .children
        .iter()
        .find(|child| child.name == "nresults")?;
    number.text.trim().parse().ok().filter(|count| *count > 0)
}

pub(crate) fn handle<T: Tree>(call: &Call<'_>, tree: &T) -> Answer<Response> {
    let question = call
        .question()?
        .ok_or_else(|| Refusal::bad_request("A report needs a request body"))?;
    let folder = call.path();
    tree.folder(&folder)?;
    let plan = Plan::report(call, &question);
    let mut results = Results {
        writer: Writer {
            call,
            plan: &plan,
            out: Multistatus::new(call.dav),
        },
        tree,
        folder: folder.iter().map(|part| (*part).to_owned()).collect(),
    };
    if question.is(crate::DAV, "sync-collection") {
        sync(tree, &question, &mut results)?;
    } else if call.dav.multiget.is_some_and(|name| name.is(&question)) {
        multiget(tree, &question, &mut results)?;
    } else {
        tree.report(&folder, &question, &mut results)?;
    }
    results.writer.out.finish(&plan, tree)
}

fn multiget<T: Tree>(
    tree: &T,
    question: &crate::xml::Element,
    results: &mut Results<'_, '_>,
) -> Answer<()> {
    let call = results.writer.call;
    let folder = results.folder.clone();
    let folder: Vec<&str> = folder.iter().map(String::as_str).collect();
    let hrefs: Vec<&str> = question
        .children
        .iter()
        .filter(|child| child.is(crate::DAV, "href"))
        .map(|child| child.text.trim())
        .collect();
    let name_of = |href: &str| {
        let mut parts = call.below_home(href)?;
        let name = parts.pop()?;
        (parts == folder).then_some(name)
    };
    for some in hrefs.chunks(NAMED_AT_ONCE) {
        let wanted: Vec<_> = some.iter().map(|href| name_of(href)).collect();
        let names: Vec<&str> = wanted.iter().flatten().map(String::as_str).collect();
        let found: HashMap<String, Entry> = tree
            .several(&folder, &names)?
            .into_iter()
            .map(|entry| (entry.name.clone(), entry))
            .collect();
        let mut entries = Vec::new();
        for (href, name) in some.iter().zip(&wanted) {
            match name.as_ref().and_then(|name| found.get(name)) {
                Some(entry) => entries.push(entry.clone()),
                None => results.writer.out.missing(href),
            }
        }
        results.writer.write(tree, &folder, entries)?;
    }
    Ok(())
}

fn since(question: &crate::xml::Element) -> Answer<Option<String>> {
    let sent = question
        .child(crate::DAV, "sync-token")
        .map(|token| token.text.trim())
        .unwrap_or_default();
    if sent.is_empty() {
        return Ok(None);
    }
    let place = sent
        .strip_prefix(TOKEN)
        .ok_or_else(Refusal::unknown_token)?;
    Ok(Some(place.to_owned()))
}

fn sync<T: Tree>(
    tree: &T,
    question: &crate::xml::Element,
    results: &mut Results<'_, '_>,
) -> Answer<()> {
    let folder = results.folder.clone();
    let folder: Vec<&str> = folder.iter().map(String::as_str).collect();
    let prefix = results.writer.call.address(&folder);
    let mut place = since(question)?;
    let mut room = limit(question).unwrap_or(usize::MAX);
    loop {
        let round = tree.changes(&folder, place.as_deref(), room.min(AT_ONCE))?;
        let round = round.ok_or_else(Refusal::unknown_token)?;
        room = room.saturating_sub(round.changed.len() + round.gone.len());
        results.writer.write(tree, &folder, round.changed)?;
        for name in &round.gone {
            let mut href = prefix.clone();
            path::encode(&mut href, name);
            results.writer.out.missing(&href);
        }
        results.writer.out.flush()?;
        place = Some(round.token);
        if !round.more {
            break;
        }
        if room == 0 {
            results.writer.out.cut_short(&prefix);
            break;
        }
    }
    results.writer.out.token(&token(&place.unwrap_or_default()));
    Ok(())
}
