use std::collections::{BTreeMap, BTreeSet};

use super::{Account, Answer, FaultKind, Letter, at_most, fault, missing};
use crate::blobs::Blob;
use crate::mail::{Address, Change, Changes, Drawing, Header, Message, Query, Thread, ThreadPage};
use crate::testing::stand_ins::StandIns;

const MAX_PAGE: u32 = 100;
const MAX_TEXT: usize = 200;
const MAX_THREADS: usize = 50;
const MAX_MESSAGES: usize = 20;
const MAX_PEOPLE: u32 = 20;
const MAX_CHANGES: u32 = 500;

fn matches(letter: &Letter, query: &Query) -> bool {
    let header = &letter.message.header;
    let text = query.text.to_lowercase();
    let found = [&header.subject, &header.sender, &header.recipients]
        .iter()
        .any(|field| field.to_lowercase().contains(&text));
    let label = query.label.to_lowercase();
    found
        && (label.is_empty() || header.labels.contains(&label))
        && query
            .mailbox
            .as_ref()
            .is_none_or(|id| letter.mailbox() == id)
}

fn summary(letters: &[&Letter]) -> Option<Thread> {
    let newest = letters.last()?;
    let header = &newest.message.header;
    let unread = letters
        .iter()
        .filter(|one| !one.message.header.read)
        .count();
    let any = |wanted: fn(&Header) -> bool| {
        let mut all = letters.iter();
        all.any(|one| wanted(&one.message.header))
    };
    let labels: BTreeSet<&String> = letters
        .iter()
        .flat_map(|one| &one.message.header.labels)
        .collect();
    Some(Thread {
        id: header.thread.clone(),
        mailbox: newest.mailbox().to_owned(),
        message: header.id.clone(),
        subject: header.subject.clone(),
        sender: header.sender.clone(),
        sender_address: header.sender_address.clone(),
        recipients: header.recipients.clone(),
        preview: header.preview.clone(),
        labels: labels.into_iter().cloned().collect(),
        messages: letters.len() as u64,
        unread: unread as u64,
        starred: any(|one| one.starred),
        has_attachments: any(|one| one.has_attachments),
        draft: any(|one| one.draft),
        at: header.at,
    })
}

fn position(thread: &Thread) -> (i64, u64) {
    let id = thread.id.parse().unwrap_or_default();
    (thread.at.unix_micros(), id)
}

fn cursor(after: &str) -> Answer<(i64, u64)> {
    let parts = after.split_once('.');
    let parsed = parts.and_then(|(at, id)| Some((at.parse().ok()?, id.parse().ok()?)));
    parsed.map_or_else(
        || fault(FaultKind::Invalid, "the cursor is not from this list"),
        Ok,
    )
}

pub(super) fn threads(
    account: &Account,
    query: &Query,
    after: Option<&str>,
    limit: u32,
) -> Answer<ThreadPage> {
    at_most(query.text.len(), MAX_TEXT)?;
    let mut found: BTreeMap<&str, Vec<&Letter>> = BTreeMap::new();
    for letter in account.letters.iter().filter(|one| matches(one, query)) {
        let thread = letter.message.header.thread.as_str();
        found.entry(thread).or_default().push(letter);
    }
    let mut all: Vec<Thread> = found
        .values()
        .filter_map(|letters| summary(letters))
        .filter(|thread| !query.unread || thread.unread > 0)
        .filter(|thread| !query.starred || thread.starred)
        .collect();
    all.sort_by_key(|thread| std::cmp::Reverse(position(thread)));
    if let Some(after) = after {
        let after = cursor(after)?;
        all.retain(|thread| position(thread) < after);
    }
    let limit = limit.clamp(1, MAX_PAGE) as usize;
    let next = (all.len() > limit).then(|| {
        let (at, id) = position(&all[limit - 1]);
        format!("{at}.{id}")
    });
    all.truncate(limit);
    Ok(ThreadPage { items: all, next })
}

pub(super) fn headers(account: &Account, threads: &[String]) -> Answer<Vec<Header>> {
    at_most(threads.len(), MAX_THREADS)?;
    let letters = account.letters.iter();
    let wanted = letters.filter(|one| threads.contains(&one.message.header.thread));
    Ok(wanted.map(|one| one.message.header.clone()).collect())
}

fn letter<'a>(account: &'a Account, id: &str) -> Answer<&'a Letter> {
    let mut all = account.letters.iter();
    let found = all.find(|one| one.message.header.id == id);
    found.map_or_else(missing, Ok)
}

pub(super) fn messages(account: &Account, ids: &[String]) -> Answer<Vec<Message>> {
    at_most(ids.len(), MAX_MESSAGES)?;
    let found = ids.iter().map(|id| letter(account, id));
    found.map(|one| Ok(one?.message.clone())).collect()
}

pub(super) fn recent_people(account: &Account, text: &str, limit: u32) -> Vec<Address> {
    let text = text.to_lowercase();
    let mut seen = BTreeSet::new();
    let people = account.letters.iter().rev().flat_map(|one| {
        let author = one.message.author.iter();
        author.chain(&one.message.recipients).cloned()
    });
    let found = people.filter(|one| {
        let known = format!("{} {}", one.name, one.address).to_lowercase();
        known.contains(&text) && seen.insert(one.address.clone())
    });
    found.take(limit.min(MAX_PEOPLE) as usize).collect()
}

pub(super) fn changes(
    account: &Account,
    now: u64,
    since: Option<&str>,
    limit: u32,
) -> Answer<Changes> {
    let Some(since) = since else {
        return Ok(Changes {
            token: now.to_string(),
            ..Changes::default()
        });
    };
    let Ok(since) = since.parse::<u64>() else {
        return fault(FaultKind::Invalid, "the token is not from here");
    };
    let mut latest = BTreeMap::new();
    for (seq, thread, mailbox) in account.log.iter().filter(|(seq, ..)| *seq > since) {
        latest.insert((thread, mailbox), *seq);
    }
    let mut ordered: Vec<_> = latest.into_iter().collect();
    ordered.sort_by_key(|(_, seq)| *seq);
    let limit = limit.clamp(1, MAX_CHANGES) as usize;
    let more = ordered.len() > limit;
    ordered.truncate(limit);
    let token = match ordered.last() {
        Some((_, seq)) if more => *seq,
        _ => now,
    };
    let threads = ordered.into_iter().map(|((thread, mailbox), _)| {
        let mut letters = account.letters.iter();
        let there =
            letters.any(|one| one.message.header.thread == *thread && one.mailbox() == mailbox);
        Change {
            thread: thread.clone(),
            mailbox: mailbox.clone(),
            gone: !there,
        }
    });
    Ok(Changes {
        token: token.to_string(),
        threads: threads.collect(),
        mailboxes: account.mailboxes_changed > since,
        more,
    })
}

impl StandIns {
    pub(super) fn open_mail_part(&mut self, message: &str, index: u32) -> Answer<Blob> {
        let account = self.mail.account(&self.acting);
        let attached = &letter(account, message)?.attached;
        let Some(blob) = attached.get(index as usize).cloned() else {
            return missing();
        };
        let found = self.blobs.iter().find(|stored| stored.blob.id == blob);
        found.map_or_else(missing, |stored| Ok(stored.blob.clone()))
    }

    pub(super) fn mail_source_of(&mut self, message: &str) -> Answer<Blob> {
        let found = &letter(self.mail.account(&self.acting), message)?.message;
        let raw = format!(
            "From: {}\r\nTo: {}\r\nSubject: {}\r\n\r\n{}",
            found.header.sender, found.header.recipients, found.header.subject, found.text,
        );
        Ok(self.new_blob("message.eml", "message/rfc822", raw.into_bytes()))
    }
}

/// A local test has nothing that draws, so there are no blocks.
pub(super) fn drawing(account: &Account, message: &str) -> Answer<Drawing> {
    letter(account, message)?;
    Ok(Drawing {
        message: message.to_owned(),
        blocks: "[]".to_owned(),
        remote_pictures: 0,
        cut: false,
    })
}
