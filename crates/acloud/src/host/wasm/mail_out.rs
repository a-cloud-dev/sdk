use super::Answer;
use super::bindings::acloud::platform::mail as wit_mail;
use super::bindings::acloud::platform::mail_delivery as wit_delivery;
use super::bindings::acloud::platform::mail_submission as wit;
use crate::Timestamp;
use crate::mail::{
    Action, Address, Content, Delivery, Draft, Identity, Rule, RuleField, Sending, State,
    Submission, Vacation,
};

fn seconds(at: Timestamp) -> u64 {
    u64::try_from(at.unix_micros() / 1_000_000).unwrap_or_default()
}

fn time(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(i64::try_from(seconds).unwrap_or(i64::MAX))
}

fn addresses(wanted: &[Address]) -> Vec<wit_mail::Address> {
    wanted
        .iter()
        .map(|one| wit_mail::Address {
            name: one.name.clone(),
            address: one.address.clone(),
        })
        .collect()
}

fn draft(wanted: &Draft) -> wit::Draft {
    let attachments = wanted.attachments.iter().map(|one| wit::Attachment {
        content: match &one.content {
            Content::Blob(id) => wit::Content::Blob(id.clone()),
            Content::Part { message, index } => wit::Content::Part(wit::PartRef {
                message: message.clone(),
                index: *index,
            }),
        },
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
        quotes: wanted.quotes.clone(),
        in_reply_to: wanted.in_reply_to.clone(),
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
        draft: found.draft,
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

pub(crate) fn mail_save_draft(wanted: &Draft, replaces: Option<&str>, key: &str) -> Answer<String> {
    Ok(wit::save_draft(&draft(wanted), replaces, key)?)
}

pub(crate) fn mail_send(wanted: &Draft, options: &Sending) -> Answer<Submission> {
    let options = wit::SendOptions {
        replaces: options.replaces.clone(),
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

fn rule_out(wanted: &Rule) -> wit_delivery::Rule {
    wit_delivery::Rule {
        field: match wanted.field {
            RuleField::Sender => wit_delivery::Field::Sender,
            RuleField::Recipient => wit_delivery::Field::Recipient,
            RuleField::Subject => wit_delivery::Field::Subject,
        },
        contains: wanted.contains.clone(),
        action: match &wanted.action {
            Action::MoveTo(mailbox) => wit_delivery::Action::MoveTo(mailbox.clone()),
            Action::MarkRead => wit_delivery::Action::MarkRead,
            Action::Star => wit_delivery::Action::Star,
        },
        enabled: wanted.enabled,
    }
}

fn rule_in(found: wit_delivery::Rule) -> Rule {
    Rule {
        field: match found.field {
            wit_delivery::Field::Sender => RuleField::Sender,
            wit_delivery::Field::Recipient => RuleField::Recipient,
            wit_delivery::Field::Subject => RuleField::Subject,
        },
        contains: found.contains,
        action: match found.action {
            wit_delivery::Action::MoveTo(mailbox) => Action::MoveTo(mailbox),
            wit_delivery::Action::MarkRead => Action::MarkRead,
            wit_delivery::Action::Star => Action::Star,
        },
        enabled: found.enabled,
    }
}

pub(crate) fn mail_rules() -> Answer<Vec<Rule>> {
    Ok(wit_delivery::get_rules()?
        .into_iter()
        .map(rule_in)
        .collect())
}

pub(crate) fn mail_set_rules(rules: &[Rule]) -> Answer<()> {
    let rules: Vec<_> = rules.iter().map(rule_out).collect();
    Ok(wit_delivery::set_rules(&rules)?)
}

pub(crate) fn mail_vacation() -> Answer<Vacation> {
    let found = wit_delivery::get_vacation()?;
    Ok(Vacation {
        enabled: found.enabled,
        subject: found.subject,
        text: found.text,
        start: found.start.map(time),
        end: found.end.map(time),
    })
}

pub(crate) fn mail_set_vacation(wanted: &Vacation) -> Answer<()> {
    let wanted = wit_delivery::Vacation {
        enabled: wanted.enabled,
        subject: wanted.subject.clone(),
        text: wanted.text.clone(),
        start: wanted.start.map(seconds),
        end: wanted.end.map(seconds),
    };
    Ok(wit_delivery::set_vacation(&wanted)?)
}

pub(crate) fn mail_signature() -> Answer<String> {
    Ok(wit_delivery::get_signature()?)
}

pub(crate) fn mail_set_signature(signature: &str) -> Answer<()> {
    Ok(wit_delivery::set_signature(signature)?)
}
