//! The search of the plugin, over the entries it has put.

use std::hash::{DefaultHasher, Hash, Hasher};

use super::StandIns;
use crate::Subject;
use crate::host::{Fault, FaultKind};
use crate::search::{Entry, Found, Hit, Sifted};

type Answer<T> = Result<T, Fault>;

const MAX_HITS: u32 = 50;
const MAX_PAGE: u32 = 100;
const MAX_LOOKED_AT: usize = 100;
const MAX_SIFTED: usize = 100;
const MAX_QUERY_CHARS: usize = 200;
const SNIPPET_WORDS: usize = 28;

fn words(text: &str) -> Vec<String> {
    let parts = text.split(|c: char| !c.is_alphanumeric());
    let parts = parts.filter(|word| !word.is_empty());
    parts.map(str::to_lowercase).collect()
}

fn snippet(text: &str, wanted: &[String]) -> String {
    let all: Vec<&str> = text.split_whitespace().collect();
    let matches = |word: &&str| words(word).iter().any(|found| wanted.contains(found));
    let at = all.iter().position(matches).unwrap_or_default();
    let start = at.min(all.len().saturating_sub(SNIPPET_WORDS));
    let shown = all.iter().skip(start).take(SNIPPET_WORDS);
    shown.copied().collect::<Vec<_>>().join(" ")
}

fn hit(entry: &Entry, wanted: &[String]) -> Hit {
    Hit {
        id: entry.id.clone(),
        about: entry.about.clone(),
        title: entry.title.clone(),
        snippet: snippet(&entry.text, wanted),
        path: entry.path.clone(),
        changed_at: entry.changed_at,
    }
}

fn tokens(query: &str) -> Vec<String> {
    let mut found = vec![String::new()];
    let mut is_quoted = false;
    for letter in query.chars().take(MAX_QUERY_CHARS) {
        is_quoted ^= letter == '"';
        if letter.is_whitespace() && !is_quoted {
            found.push(String::new());
        } else if let Some(last) = found.last_mut() {
            last.push(letter);
        }
    }
    found
}

fn stand_together(text: &[String], part: &[String]) -> bool {
    text.windows(part.len()).any(|found| found == part)
}

#[derive(Default)]
struct Wording {
    wanted: Vec<String>,
    phrases: Vec<Vec<String>>,
    unwanted: Vec<Vec<String>>,
}

impl Wording {
    fn of(query: &str) -> Self {
        let mut wording = Self::default();
        for token in tokens(query) {
            let found = words(&token);
            if found.is_empty() {
                continue;
            }
            if token.starts_with('-') {
                wording.unwanted.push(found);
                continue;
            }
            if token.len() > 1 && token.starts_with('"') && token.ends_with('"') {
                wording.phrases.push(found.clone());
            }
            wording.wanted.extend(found);
        }
        wording
    }

    fn has_phrases(&self, text: &[String]) -> bool {
        self.phrases.iter().all(|part| stand_together(text, part))
    }

    /// Whether the title alone fits, or `None` when the entry does not fit.
    fn fits(&self, entry: &Entry) -> Option<bool> {
        let (title, text) = (words(&entry.title), words(&entry.text));
        let is_in =
            |part: &Vec<String>| stand_together(&title, part) || stand_together(&text, part);
        if self.unwanted.iter().any(is_in) {
            return None;
        }
        let starts = |w: &String| title.iter().any(|t| t.starts_with(w.as_str()));
        if self.wanted.iter().all(starts) && self.has_phrases(&title) {
            return Some(true);
        }
        let all = [title, text].concat();
        let is_named = self.wanted.iter().all(|w| all.contains(w));
        (is_named && self.has_phrases(&all)).then_some(false)
    }
}

type Position = (i64, String);

fn position(entry: &Entry) -> Position {
    (entry.changed_at.unix_micros(), entry.id.clone())
}

fn told(of: u64, (micros, id): &Position) -> String {
    let id: String = id.bytes().map(|byte| format!("{byte:02x}")).collect();
    format!("{of:016x}+{micros}/{id}=")
}

fn read(next: &str, of: u64) -> Option<Position> {
    let (search, position) = next.strip_suffix('=')?.split_once('+')?;
    let (micros, id) = position.split_once('/')?;
    if search != format!("{of:016x}") || !id.is_ascii() || id.len() % 2 == 1 {
        return None;
    }
    let bytes = (0..id.len()).step_by(2);
    let bytes: Result<Vec<u8>, _> = bytes
        .map(|at| u8::from_str_radix(&id[at..at + 2], 16))
        .collect();
    let id = String::from_utf8(bytes.ok()?).ok()?;
    Some((micros.parse().ok()?, id))
}

impl StandIns {
    fn is_shown(&self, entry: &Entry, about: Option<&Subject>) -> bool {
        about.is_none_or(|one| entry.about.contains(one))
            && self.sees(&self.acting, &entry.about).unwrap_or(false)
    }

    fn require_person(&self) -> Answer<()> {
        if self.background {
            return Err(Fault::new(FaultKind::Denied, "only a person searches"));
        }
        Ok(())
    }

    pub(super) fn find_entries(
        &self,
        query: &str,
        about: Option<&Subject>,
        limit: u32,
    ) -> Answer<Vec<Hit>> {
        self.require_person()?;
        let wording = Wording::of(query);
        if wording.wanted.is_empty() {
            return Ok(Vec::new());
        }
        let mut found: Vec<(bool, &Entry)> = self
            .search
            .values()
            .filter(|entry| self.is_shown(entry, about))
            .filter_map(|entry| Some((wording.fits(entry)?, entry)))
            .collect();
        found.sort_by(|(a_title, a), (b_title, b)| {
            let newer = b.changed_at.cmp(&a.changed_at);
            b_title.cmp(a_title).then(newer).then(a.id.cmp(&b.id))
        });
        found.truncate(limit.clamp(1, MAX_HITS) as usize);
        let hits = found.into_iter().map(|(_, one)| hit(one, &wording.wanted));
        Ok(hits.collect())
    }

    pub(super) fn newest_entries(
        &self,
        query: &str,
        about: Option<&Subject>,
        after: Option<&str>,
        limit: u32,
    ) -> Answer<Found> {
        self.require_person()?;
        let of = self.search_asked(query, about);
        let after = after.map(|next| {
            let message = "`after` is not the `next` of a page of this search";
            read(next, of).ok_or_else(|| Fault::new(FaultKind::Invalid, message))
        });
        let after = after.transpose()?;
        let wording = Wording::of(query);
        if wording.wanted.is_empty() {
            return Ok(Found::default());
        }
        let mut entries: Vec<(Position, &Entry)> = self
            .search
            .values()
            .map(|entry| (position(entry), entry))
            .filter(|(at, _)| after.as_ref().is_none_or(|after| at < after))
            .collect();
        entries.sort_by(|(a, _), (b, _)| b.cmp(a));
        let is_hit = |entry: &Entry| self.is_shown(entry, about) && wording.fits(entry).is_some();
        let limit = limit.clamp(1, MAX_PAGE) as usize;
        let mut found = Found::default();
        for (looked_at, (_, entry)) in entries.iter().enumerate() {
            if found.hits.len() == limit || looked_at == MAX_LOOKED_AT {
                found.next = Some(told(of, &entries[looked_at - 1].0));
                break;
            }
            if is_hit(entry) {
                found.hits.push(hit(entry, &wording.wanted));
            }
        }
        Ok(found)
    }

    pub(super) fn sifted_entries(&self, query: &str, ids: &[String]) -> Answer<Sifted> {
        self.require_person()?;
        if ids.len() > MAX_SIFTED {
            return Err(Fault::new(FaultKind::Limit, "100 ids at most at once"));
        }
        if query.chars().count() > MAX_QUERY_CHARS {
            let message = "a query has 200 characters at most";
            return Err(Fault::new(FaultKind::Limit, message));
        }
        let wording = Wording::of(query);
        if wording.wanted.is_empty() {
            let message = "the query names no word to look for";
            return Err(Fault::new(FaultKind::Invalid, message));
        }
        let known = self.search.values().filter(|one| ids.contains(&one.id));
        let known = known.filter(|one| self.is_shown(one, None));
        let mut found = Sifted::default();
        for entry in known {
            let list = match wording.fits(entry) {
                Some(_) => &mut found.matching,
                None => &mut found.not_matching,
            };
            list.push(entry.id.clone());
        }
        Ok(found)
    }

    fn search_asked(&self, query: &str, about: Option<&Subject>) -> u64 {
        let mut asked = DefaultHasher::new();
        let about = about.map(|one| (&one.kind, &one.id));
        (&self.acting, query, about).hash(&mut asked);
        asked.finish()
    }
}
