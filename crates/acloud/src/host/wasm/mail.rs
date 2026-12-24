use super::Answer;
use super::bindings::acloud::platform::mail_submission as wit;
use crate::Timestamp;
use crate::mail::{Address, Delivery, Draft, Identity, Sending, State, Submission};

fn seconds(at: Timestamp) -> u64 {
    u64::try_from(at.unix_micros() / 1_000_000).unwrap_or_default()
}

fn time(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(i64::try_from(seconds).unwrap_or(i64::MAX))
}

fn addresses(wanted: &[Address]) -> Vec<wit::Address> {
    wanted
        .iter()
        .map(|one| wit::Address {
            name: one.name.clone(),
            address: one.address.clone(),
        })
        .collect()
}

fn draft(wanted: &Draft) -> wit::Draft {
    let attachments = wanted.attachments.iter().map(|one| wit::Attachment {
        blob: one.blob.clone(),
        content_id: one.content_id.clone(),
    });
    wit::Draft {
        identity: wanted.from.clone(),
        recipients: addresses(&wanted.recipients),
        copies: addresses(&wanted.copies),
        blind_copies: addresses(&wanted.blind_copies),
        subject: wanted.subject.clone(),
        text: wanted.text.clone(),
        document: wanted.document.clone(),
        attachments: attachments.collect(),
    }
}

fn submission(found: wit::Submission) -> Submission {
    let delivery = |one: wit::Delivery| Delivery {
        address: one.address,
        status: one.status,
        detail: one.detail,
    };
    Submission {
        id: found.id,
        state: match found.state {
            wit::State::Waiting => State::Waiting,
            wit::State::Sending => State::Sending,
            wit::State::Sent => State::Sent,
            wit::State::Failed => State::Failed,
        },
        send_at: time(found.send_at),
        subject: found.subject,
        recipients: found.recipients.into_iter().map(delivery).collect(),
        error: found.error,
    }
}

pub(crate) fn mail_identities() -> Answer<Vec<Identity>> {
    let identity = |one: wit::Identity| Identity {
        address: one.address,
        name: one.name,
        default: one.is_default,
    };
    Ok(wit::identities()?.into_iter().map(identity).collect())
}

pub(crate) fn mail_send(wanted: &Draft, options: &Sending) -> Answer<Submission> {
    let options = wit::SendOptions {
        key: options.key.clone(),
        send_at: options.send_at.map(seconds),
        undo_seconds: options.undo_seconds,
    };
    Ok(submission(wit::send(&draft(wanted), &options)?))
}

pub(crate) fn mail_cancel(id: &str) -> Answer<()> {
    Ok(wit::cancel(id)?)
}

pub(crate) fn mail_submissions(ids: &[String]) -> Answer<Vec<Submission>> {
    Ok(wit::submissions(ids)?.into_iter().map(submission).collect())
}
