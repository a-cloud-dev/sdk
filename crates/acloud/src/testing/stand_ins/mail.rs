//! Mail waiting to be sent, with the limits of the server. Nothing leaves the
//! test.

use std::collections::BTreeSet;

use super::{Local, StandIns};
use crate::Timestamp;
use crate::directory::PartyKind;
use crate::host::{Fault, FaultKind, Mailing};
use crate::mail::{Address, Delivery, Draft, Identity, Sending, State, Submission};

const MAX_KEY: usize = 128;
const MAX_WAITING: usize = 100;
const MAX_ASKED: usize = 50;
const MAX_UNDO_SECONDS: u32 = 120;
const MAX_AHEAD_SECONDS: i64 = 366 * 86_400;
const MAX_RECIPIENTS: usize = 100;
const MAX_SUBJECT_CHARS: usize = 998;
const MAX_BODY_BYTES: usize = 1024 * 1024;
const MAX_DOCUMENT_BYTES: usize = 512 * 1024;
const MAX_ATTACHMENTS: usize = 20;
const MAX_ATTACHED: u64 = 20 * 1024 * 1024;

type Answer<T> = Result<T, Fault>;

fn fault<T>(kind: FaultKind, message: &str) -> Answer<T> {
    Err(Fault::new(kind, message))
}

fn check_document(document: &str) -> Answer<()> {
    if document.len() > MAX_DOCUMENT_BYTES {
        return fault(FaultKind::Limit, "the message is too long");
    }
    let read: Option<serde_json::Value> = serde_json::from_str(document).ok();
    if read.is_some_and(|root| root["type"] == "doc") {
        return Ok(());
    }
    fault(FaultKind::Invalid, "this is not a text")
}

fn everybody(draft: &Draft) -> impl Iterator<Item = &Address> {
    let all = [&draft.recipients, &draft.copies, &draft.blind_copies];
    all.into_iter().flatten()
}

fn is_address(text: &str) -> bool {
    let parts = text.trim().rsplit_once('@');
    parts.is_some_and(|(name, domain)| !name.is_empty() && !domain.is_empty())
}

fn check(draft: &Draft) -> Answer<()> {
    draft.document.as_deref().map(check_document).transpose()?;
    if !everybody(draft).all(|one| is_address(&one.address)) {
        return fault(FaultKind::Invalid, "this is not an email address");
    }
    if everybody(draft).count() > MAX_RECIPIENTS {
        return fault(FaultKind::Limit, "at most 100 recipients");
    }
    if draft.subject.chars().count() > MAX_SUBJECT_CHARS || draft.text.len() > MAX_BODY_BYTES {
        return fault(FaultKind::Limit, "the message is too long");
    }
    Ok(())
}

fn deliveries(draft: &Draft) -> Vec<Delivery> {
    let addresses: BTreeSet<&str> = everybody(draft).map(|one| one.address.trim()).collect();
    let waiting = addresses.into_iter().map(|address| Delivery {
        address: address.to_owned(),
        status: "pending".to_owned(),
        detail: String::new(),
    });
    waiting.collect()
}

struct Letter {
    person: String,
    key: String,
    draft: Draft,
    submission: Submission,
}

/// What the mail stand-in holds, under `stand_ins().mail`. The address of a
/// person is the confirmed one, or `<id>@example.org`.
#[derive(Default)]
pub struct TestMail {
    /// Set it to act as a cloud where nobody has set up a mail server.
    pub is_off: bool,
    letters: Vec<Letter>,
    last: u64,
}

impl TestMail {
    /// Delivers what waits to be sent.
    pub fn send_waiting(&mut self) {
        let letters = self.letters.iter_mut();
        for letter in letters.filter(|one| one.submission.state == State::Waiting) {
            letter.submission.state = State::Sent;
            for delivery in &mut letter.submission.recipients {
                delivery.status = "delivered".to_owned();
            }
        }
    }

    /// What has left, the oldest first.
    pub fn sent(&self) -> Vec<&Draft> {
        let letters = self.letters.iter();
        let sent = letters.filter(|one| one.submission.state == State::Sent);
        sent.map(|one| &one.draft).collect()
    }

    fn of<'a>(&'a self, person: &'a str) -> impl DoubleEndedIterator<Item = &'a Letter> {
        self.letters.iter().filter(move |one| one.person == person)
    }

    fn queue(&mut self, person: &str, draft: &Draft, options: &Sending) -> Answer<Submission> {
        let now = Timestamp::now().unix_micros() / 1_000_000;
        let undo = i64::from(options.undo_seconds.min(MAX_UNDO_SECONDS));
        let asked = options.send_at.map(|at| at.unix_micros() / 1_000_000);
        let send_at = asked.unwrap_or(now).max(now + undo);
        if send_at > now + MAX_AHEAD_SECONDS {
            return fault(FaultKind::Limit, "at most a year ahead");
        }
        let recipients = deliveries(draft);
        if recipients.is_empty() {
            return fault(FaultKind::Invalid, "there is no recipient");
        }
        let waiting = self.of(person);
        let waiting = waiting.filter(|one| one.submission.state == State::Waiting);
        if waiting.count() >= MAX_WAITING {
            return fault(FaultKind::Limit, "100 messages are waiting");
        }
        self.last += 1;
        let submission = Submission {
            id: self.last.to_string(),
            state: State::Waiting,
            send_at: Timestamp::from_unix_seconds(send_at),
            subject: draft.subject.clone(),
            recipients,
            error: String::new(),
        };
        self.letters.push(Letter {
            person: person.to_owned(),
            key: options.key.clone(),
            draft: draft.clone(),
            submission: submission.clone(),
        });
        Ok(submission)
    }

    fn cancel(&mut self, person: &str, id: &str) -> Answer<()> {
        let mut letters = self.letters.iter();
        let found = letters.position(|one| one.person == person && one.submission.id == id);
        let Some(at) = found else {
            return fault(FaultKind::NotFound, "");
        };
        if self.letters[at].submission.state != State::Waiting {
            return fault(FaultKind::Conflict, "it has been sent");
        }
        self.letters.remove(at);
        Ok(())
    }
}

impl StandIns {
    fn sender(&self) -> Answer<String> {
        if self.background {
            return fault(FaultKind::Denied, "only a person sends mail");
        }
        Ok(self.acting.clone())
    }

    fn identity(&self, person: &str) -> Identity {
        let mut people = self.people.iter();
        let known = people.find(|one| one.kind == PartyKind::User && one.id == person);
        Identity {
            address: self
                .confirmed_address(person)
                .unwrap_or_else(|| format!("{person}@example.org")),
            name: known.map_or(&self.acting_name, |one| &one.name).clone(),
            default: true,
        }
    }

    fn check_attachments(&self, draft: &Draft) -> Answer<()> {
        if draft.attachments.len() > MAX_ATTACHMENTS {
            return fault(FaultKind::Limit, "at most 20 attachments");
        }
        let mut size = 0;
        for wanted in &draft.attachments {
            size += self.own_blob(&wanted.blob)?.blob.size;
        }
        if size > MAX_ATTACHED {
            return fault(FaultKind::Limit, "attachments are 20 MiB at most");
        }
        Ok(())
    }

    fn send_mail(&mut self, draft: &Draft, options: &Sending) -> Answer<Submission> {
        let person = self.sender()?;
        if options.key.is_empty() || options.key.len() > MAX_KEY {
            return fault(FaultKind::Invalid, "a key has 1 to 128 bytes");
        }
        if let Some(earlier) = self.mail.of(&person).find(|one| one.key == options.key) {
            return Ok(earlier.submission.clone());
        }
        if self.mail.is_off {
            return fault(FaultKind::Unavailable, "no mail server is set up");
        }
        let own = self.identity(&person).address;
        if !draft.from.eq_ignore_ascii_case(&own) {
            return fault(FaultKind::Denied, "not an address of this person");
        }
        self.check_attachments(draft)?;
        check(draft)?;
        self.mail.queue(&person, draft, options)
    }
}

impl Mailing for Local {
    fn mail_identities(&mut self) -> Answer<Vec<Identity>> {
        let held = self.0.borrow();
        let person = held.sender()?;
        let own = (!held.mail.is_off).then(|| held.identity(&person));
        Ok(own.into_iter().collect())
    }

    fn mail_send(&mut self, draft: &Draft, options: &Sending) -> Answer<Submission> {
        self.0.borrow_mut().send_mail(draft, options)
    }

    fn mail_cancel(&mut self, id: &str) -> Answer<()> {
        let mut held = self.0.borrow_mut();
        let person = held.sender()?;
        held.mail.cancel(&person, id)
    }

    /// Without ids the newest ones, as on the server.
    fn mail_submissions(&mut self, ids: &[String]) -> Answer<Vec<Submission>> {
        let held = self.0.borrow();
        let person = held.sender()?;
        if ids.len() > MAX_ASKED {
            return fault(FaultKind::Limit, "at most 50 at once");
        }
        let own = held.mail.of(&person).rev();
        let wanted = own.filter(|one| ids.is_empty() || ids.contains(&one.submission.id));
        let found = wanted.take(MAX_ASKED).map(|one| one.submission.clone());
        Ok(found.collect())
    }
}
