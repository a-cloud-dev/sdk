use std::collections::BTreeMap;

use super::{fault, object, text, token};
use crate::Timestamp;
use crate::collections::{
    Category, Delta, Entries, Entry, Fetched, Filter, Key, Object, ObjectPage, Occurrence, Role,
    Span,
};
use crate::host::{Fault, FaultKind};
use crate::testing::stand_ins::StandIns;

const MAX_ROWS: u32 = 500;
const MAX_KEYS: usize = 200;
const MAX_COLLECTIONS_PER_CALL: usize = 100;
const MAX_TEXT: usize = 100;
const MAX_PAGE_BYTES: usize = 512 * 1024;
const MAX_WINDOW: i64 = 427 * 86_400;

/// The part of a list after the cursor, and the cursor of what follows.
fn page<T>(
    all: Vec<T>,
    after: Option<&str>,
    limit: u32,
) -> Result<(Vec<T>, Option<String>), Fault> {
    let start = match after {
        Some(cursor) => cursor
            .parse()
            .or_else(|_| fault(FaultKind::Invalid, "unknown token"))?,
        None => 0,
    };
    let limit = limit.clamp(1, MAX_ROWS) as usize;
    let left = all.len().saturating_sub(start);
    let next = (left > limit).then(|| (start + limit).to_string());
    Ok((all.into_iter().skip(start).take(limit).collect(), next))
}

impl StandIns {
    /// Objects of collections whose details the person may see.
    fn detailed(&self, collections: &[&str]) -> Result<Vec<(Object, &str)>, Fault> {
        if collections.len() > MAX_COLLECTIONS_PER_CALL {
            return fault(FaultKind::Limit, "too many collections");
        }
        let mut found = Vec::new();
        for id in collections {
            let (book, role) = self.held(id)?;
            if role == Role::Busy {
                continue;
            }
            for (uid, stored) in &book.objects {
                found.push((object(book, role, uid, stored), stored.data.as_str()));
            }
        }
        Ok(found)
    }

    pub(super) fn entries(
        &self,
        collections: &[&str],
        filter: &Filter,
        after: Option<&str>,
        limit: u32,
    ) -> Result<Entries, Fault> {
        if filter
            .text
            .as_ref()
            .is_some_and(|text| text.len() > MAX_TEXT)
        {
            return fault(FaultKind::Limit, "the text is too long");
        }
        let wanted = filter.text.as_deref().unwrap_or_default().to_lowercase();
        let mut entries: Vec<Entry> = self
            .detailed(collections)?
            .into_iter()
            .filter(|(_, data)| text::title(data).to_lowercase().contains(&wanted))
            .filter(|(_, data)| {
                let names = text::categories(data);
                filter
                    .category
                    .as_ref()
                    .is_none_or(|one| names.contains(one))
            })
            .map(|(object, data)| Entry {
                key: object.key,
                etag: object.etag,
                title: text::title(data),
            })
            .collect();
        entries.sort_by_key(|entry| (entry.title.to_lowercase(), entry.key.clone()));
        let total = u32::try_from(entries.len()).unwrap_or(u32::MAX);
        let (items, next) = page(entries, after, limit)?;
        Ok(Entries { items, total, next })
    }

    pub(super) fn categories(&self, collections: &[&str]) -> Result<Vec<Category>, Fault> {
        let mut counted: BTreeMap<String, u32> = BTreeMap::new();
        for (_, data) in self.detailed(collections)? {
            for name in text::categories(data) {
                *counted.entry(name).or_default() += 1;
            }
        }
        let category = |(name, count)| Category { name, count };
        Ok(counted.into_iter().map(category).collect())
    }

    pub(super) fn objects(
        &self,
        id: &str,
        after: Option<&str>,
        limit: u32,
    ) -> Result<ObjectPage, Fault> {
        let (book, role) = self.held(id)?;
        let all = book.objects.iter();
        let all = all.map(|(uid, stored)| object(book, role, uid, stored));
        let (items, next) = page(all.collect(), after, limit)?;
        Ok(ObjectPage { items, next })
    }

    pub(super) fn fetched(&self, keys: &[Key]) -> Result<Fetched, Fault> {
        if keys.len() > MAX_KEYS {
            return fault(FaultKind::Limit, "at most 200 objects");
        }
        let mut answer = Fetched::default();
        let mut bytes = 0;
        for key in keys {
            let (book, role) = self.held(&key.collection)?;
            let Some(stored) = book.objects.get(&key.uid) else {
                continue;
            };
            let found = object(book, role, &key.uid, stored);
            bytes += found.data.len();
            if bytes > MAX_PAGE_BYTES && !answer.items.is_empty() {
                answer.rest.push(found.key);
            } else {
                answer.items.push(found);
            }
        }
        Ok(answer)
    }

    pub(super) fn between(
        &self,
        collections: &[&str],
        (start, end): (i64, i64),
        after: Option<&str>,
    ) -> Result<Span, Fault> {
        if start >= end || end.saturating_sub(start) > MAX_WINDOW {
            return fault(FaultKind::Invalid, "ask for at most 14 months at a time");
        }
        let mut found = Vec::new();
        for id in collections {
            let (book, role) = self.held(id)?;
            for (uid, stored) in &book.objects {
                let span = text::span(&stored.data);
                if let Some((from, to)) = span.filter(|(from, to)| *from < end && *to > start) {
                    found.push((object(book, role, uid, stored), from, to));
                }
            }
        }
        let (found, next) = page(found, after, MAX_ROWS)?;
        let occurrences = found.iter().map(|(object, from, to)| Occurrence {
            key: object.key.clone(),
            start: Timestamp::from_unix_seconds(*from),
            end: Timestamp::from_unix_seconds(*to),
        });
        Ok(Span {
            occurrences: occurrences.collect(),
            objects: found.into_iter().map(|(object, ..)| object).collect(),
            truncated: Vec::new(),
            next,
        })
    }

    pub(super) fn delta(&self, id: &str, since: Option<&str>, limit: u32) -> Result<Delta, Fault> {
        let (book, role) = self.held(id)?;
        let from: u64 = match since {
            Some(since) => since
                .strip_prefix('t')
                .and_then(|number| number.parse().ok())
                .map_or_else(|| fault(FaultKind::Invalid, "unknown token"), Ok)?,
            None => 0,
        };
        let kept = book
            .objects
            .iter()
            .map(|(uid, stored)| (stored.revision, uid, Some(stored)));
        let gone = book
            .removed
            .iter()
            .map(|(uid, revision)| (*revision, uid, None));
        let mut all: Vec<_> = kept
            .chain(gone.filter(|_| since.is_some()))
            .filter(|(revision, ..)| *revision > from)
            .collect();
        all.sort_by_key(|(revision, ..)| *revision);
        let limit = limit.clamp(1, MAX_ROWS) as usize;
        let more = all.len() > limit;
        all.truncate(limit);
        let mut delta = Delta {
            token: match all.last() {
                Some((revision, ..)) if more => format!("t{revision}"),
                _ => token(book),
            },
            more,
            ..Delta::default()
        };
        for (_, uid, stored) in all {
            match stored {
                Some(stored) => delta.changed.push(object(book, role, uid, stored)),
                None => delta.removed.push(uid.clone()),
            }
        }
        Ok(delta)
    }
}
