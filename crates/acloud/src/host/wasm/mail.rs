use super::Answer;
use super::bindings::acloud::platform::mail as wit;
use super::services::blob;
use crate::Timestamp;
use crate::blobs::Blob;
use crate::mail::{
    Address, Change, Changes, Drawing, Header, Mailbox, Marks, Message, Part, Purpose, Query,
    Selection, Thread, ThreadPage,
};

fn time(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(i64::try_from(seconds).unwrap_or(i64::MAX))
}

fn purpose(found: wit::Purpose) -> Purpose {
    match found {
        wit::Purpose::Inbox => Purpose::Inbox,
        wit::Purpose::Drafts => Purpose::Drafts,
        wit::Purpose::Sent => Purpose::Sent,
        wit::Purpose::Archive => Purpose::Archive,
        wit::Purpose::Junk => Purpose::Junk,
        wit::Purpose::Trash => Purpose::Trash,
        wit::Purpose::Other => Purpose::Other,
    }
}

fn mailbox(found: wit::Mailbox) -> Mailbox {
    Mailbox {
        id: found.id,
        name: found.name,
        purpose: purpose(found.purpose),
        total: found.total,
        unread: found.unread,
    }
}

fn address(found: wit::Address) -> Address {
    Address {
        name: found.name,
        address: found.address,
    }
}

fn addresses(found: Vec<wit::Address>) -> Vec<Address> {
    found.into_iter().map(address).collect()
}

fn thread(found: wit::Thread) -> Thread {
    Thread {
        id: found.id,
        mailbox: found.mailbox,
        message: found.message,
        subject: found.subject,
        sender: found.sender,
        sender_address: found.sender_address,
        recipients: found.recipients,
        preview: found.preview,
        labels: found.labels,
        messages: found.messages,
        unread: found.unread,
        starred: found.is_starred,
        has_attachments: found.has_attachments,
        draft: found.is_draft,
        at: time(found.at),
    }
}

fn header(found: wit::Header) -> Header {
    Header {
        id: found.id,
        thread: found.thread,
        mailboxes: found.mailboxes,
        subject: found.subject,
        sender: found.sender,
        sender_address: found.sender_address,
        recipients: found.recipients,
        copies: found.copies,
        labels: found.labels,
        read: found.is_read,
        starred: found.is_starred,
        draft: found.is_draft,
        answered: found.is_answered,
        preview: found.preview,
        has_attachments: found.has_attachments,
        size: found.size,
        at: time(found.at),
    }
}

fn part(found: wit::Part) -> Part {
    Part {
        index: found.index,
        name: found.name,
        media_type: found.media_type,
        size: found.size,
        content_id: found.content_id,
        inline: found.is_inline,
    }
}

fn message(found: wit::Message) -> Message {
    Message {
        header: header(found.header),
        message_id: found.message_id,
        author: found.author.map(address),
        reply_to: addresses(found.reply_to),
        recipients: addresses(found.recipients),
        copies: addresses(found.copies),
        blind_copies: addresses(found.blind_copies),
        text: found.text,
        parts: found.parts.into_iter().map(part).collect(),
        truncated: found.is_truncated,
    }
}

fn selection(wanted: &Selection) -> wit::Selection {
    wit::Selection {
        threads: wanted.threads.clone(),
        messages: wanted.messages.clone(),
        mailbox: wanted.mailbox.clone(),
    }
}

pub(crate) fn mail_mailboxes() -> Answer<Vec<Mailbox>> {
    Ok(wit::mailboxes()?.into_iter().map(mailbox).collect())
}

pub(crate) fn mail_create_mailbox(name: &str) -> Answer<Mailbox> {
    Ok(mailbox(wit::create_mailbox(name)?))
}

pub(crate) fn mail_rename_mailbox(id: &str, name: &str) -> Answer<()> {
    Ok(wit::rename_mailbox(id, name)?)
}

pub(crate) fn mail_delete_mailbox(id: &str) -> Answer<()> {
    Ok(wit::delete_mailbox(id)?)
}

pub(crate) fn mail_labels() -> Answer<Vec<String>> {
    Ok(wit::labels()?)
}

pub(crate) fn mail_threads(query: &Query, after: Option<&str>, limit: u32) -> Answer<ThreadPage> {
    let query = wit::Query {
        mailbox: query.mailbox.clone(),
        text: query.text.clone(),
        label: query.label.clone(),
        unread: query.unread,
        starred: query.starred,
    };
    let found = wit::threads(&query, after, limit)?;
    Ok(ThreadPage {
        items: found.items.into_iter().map(thread).collect(),
        next: found.next,
    })
}

pub(crate) fn mail_headers(threads: &[String]) -> Answer<Vec<Header>> {
    Ok(wit::thread_headers(threads)?
        .into_iter()
        .map(header)
        .collect())
}

pub(crate) fn mail_messages(ids: &[String]) -> Answer<Vec<Message>> {
    Ok(wit::messages(ids)?.into_iter().map(message).collect())
}

pub(crate) fn mail_open_part(message: &str, index: u32) -> Answer<Blob> {
    Ok(blob(wit::open_part(message, index)?))
}

pub(crate) fn mail_display(message: &str) -> Answer<Drawing> {
    let found = wit::display(message)?;
    Ok(Drawing {
        message: found.message,
        blocks: found.blocks,
        remote_pictures: found.remote_pictures,
        cut: found.is_cut,
    })
}

pub(crate) fn mail_source(message: &str) -> Answer<Blob> {
    Ok(blob(wit::source(message)?))
}

pub(crate) fn mail_recent_people(text: &str, limit: u32) -> Answer<Vec<Address>> {
    Ok(addresses(wit::recent_people(text, limit)?))
}

pub(crate) fn mail_changes_since(token: Option<&str>, limit: u32) -> Answer<Changes> {
    let found = wit::changes_since(token, limit)?;
    let change = |one: wit::Change| Change {
        thread: one.thread,
        mailbox: one.mailbox,
        gone: one.gone,
    };
    Ok(Changes {
        token: found.token,
        threads: found.threads.into_iter().map(change).collect(),
        mailboxes: found.mailboxes,
        more: found.more,
    })
}

pub(crate) fn mail_mark(wanted: &Selection, marks: &Marks) -> Answer<()> {
    let marks = wit::Marks {
        is_read: marks.read,
        is_starred: marks.starred,
        add_labels: marks.add_labels.clone(),
        remove_labels: marks.remove_labels.clone(),
    };
    Ok(wit::mark(&selection(wanted), &marks)?)
}

pub(crate) fn mail_move(wanted: &Selection, mailbox: &str) -> Answer<()> {
    Ok(wit::move_to(&selection(wanted), mailbox)?)
}

pub(crate) fn mail_remove(wanted: &Selection) -> Answer<()> {
    Ok(wit::remove(&selection(wanted))?)
}
