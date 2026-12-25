//! Who may see a subject, for notifications to everyone and for the search of
//! the plugin.

use std::collections::BTreeSet;

use super::StandIns;
use super::telling::require_seen;
use crate::Subject;
use crate::host::{Fault, FaultKind};
use crate::search::{Entry, Hit};
use crate::subject::FILE;

type Answer<T> = Result<T, Fault>;

const EVERYONE: &str = "everyone";
const MAX_EVERYONE: usize = 5000;
const MAX_HITS: u32 = 50;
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

impl StandIns {
    pub(super) fn recipients(&self, to: &[String], about: &[Subject]) -> Answer<Vec<String>> {
        let (files, things): (Vec<_>, Vec<_>) =
            about.iter().cloned().partition(|one| one.kind == FILE);
        require_seen(&things)?;
        if !files.is_empty() {
            return self.who_opens(to, &things, &files);
        }
        if !to.iter().any(|id| id == EVERYONE) {
            return self.who_sees(to, about);
        }
        let people = self.people.iter();
        let people = people.filter(|party| party.kind == crate::directory::PartyKind::User);
        let mut all: BTreeSet<String> = people.map(|party| party.id.clone()).collect();
        all.insert(self.acting.clone());
        let all: Vec<String> = all.into_iter().collect();
        let told = self.who_sees(&all, about)?;
        if told.len() > MAX_EVERYONE {
            let message = "everyone is more than 5000 people here";
            return Err(Fault::new(FaultKind::Limit, message));
        }
        Ok(told)
    }

    fn who_opens(
        &self,
        to: &[String],
        things: &[Subject],
        files: &[Subject],
    ) -> Answer<Vec<String>> {
        if to.iter().any(|id| id == EVERYONE) {
            let message = "name the people who hear of a file";
            return Err(Fault::new(FaultKind::Invalid, message));
        }
        files
            .iter()
            .try_for_each(|one| self.file(&one.id).map(drop))?;
        let mut told = self.who_sees(to, things)?;
        told.retain(|person| files.iter().all(|one| self.opens(person, &one.id)));
        Ok(told)
    }

    fn who_sees(&self, people: &[String], about: &[Subject]) -> Answer<Vec<String>> {
        let mut told = Vec::new();
        for person in people {
            if self.sees(person, about)? {
                told.push(person.clone());
            }
        }
        Ok(told)
    }

    pub(super) fn find_entries(
        &self,
        query: &str,
        about: Option<&Subject>,
        limit: u32,
    ) -> Answer<Vec<Hit>> {
        if self.background {
            return Err(Fault::new(FaultKind::Denied, "only a person searches"));
        }
        let query: String = query.chars().take(MAX_QUERY_CHARS).collect();
        let wanted = words(&query);
        if wanted.is_empty() {
            return Ok(Vec::new());
        }
        let mut found: Vec<(bool, &Entry)> = self
            .search
            .values()
            .filter(|entry| about.is_none_or(|one| entry.about.contains(one)))
            .filter(|entry| self.sees(&self.acting, &entry.about).unwrap_or(false))
            .filter_map(|entry| {
                let title = words(&entry.title);
                let starts = |w: &String| title.iter().any(|t| t.starts_with(w.as_str()));
                let in_title = wanted.iter().all(starts);
                let all = [title.clone(), words(&entry.text)].concat();
                let named = wanted.iter().all(|w| all.contains(w));
                (in_title || named).then_some((in_title, entry))
            })
            .collect();
        found.sort_by(|(a_title, a), (b_title, b)| {
            let newer = b.changed_at.cmp(&a.changed_at);
            b_title.cmp(a_title).then(newer).then(a.id.cmp(&b.id))
        });
        found.truncate(limit.clamp(1, MAX_HITS) as usize);
        let hits = found.into_iter().map(|(_, entry)| hit(entry, &wanted));
        Ok(hits.collect())
    }
}
