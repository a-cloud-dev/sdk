use super::{Answer, FaultKind, TestMail, at_most, fault, missing};
use crate::Timestamp;
use crate::mail::{
    Address, Delivery, Draft, Identity, Message, Purpose, Rule, Sending, State, Submission,
    Vacation,
};

const MAX_KEY: usize = 128;
const MAX_WAITING: usize = 100;
const MAX_ASKED: usize = 50;
const MAX_UNDO_SECONDS: u32 = 120;
const MAX_AHEAD_SECONDS: i64 = 366 * 86_400;
const MAX_RULES: usize = 100;
const MAX_WORDS: usize = 4000;
const MAX_CONTAINS: usize = 200;
const MAX_RECIPIENTS: usize = 100;
const MAX_SUBJECT_CHARS: usize = 998;
const MAX_BODY_BYTES: usize = 1024 * 1024;

fn check_key(key: &str) -> Answer<()> {
    if key.is_empty() || key.len() > MAX_KEY {
        return fault(FaultKind::Invalid, "a key has 1 to 128 bytes");
    }
    Ok(())
}

fn check_size(draft: &Draft) -> Answer<()> {
    let people = draft.recipients.len() + draft.copies.len() + draft.blind_copies.len();
    if people > MAX_RECIPIENTS {
        return fault(FaultKind::Limit, "at most 100 recipients");
    }
    let body = draft.text.len() + draft.document.as_deref().map_or(0, str::len);
    if draft.subject.chars().count() > MAX_SUBJECT_CHARS || body > MAX_BODY_BYTES {
        return fault(FaultKind::Limit, "the message is too long");
    }
    Ok(())
}

fn listed(people: &[Address]) -> String {
    let all: Vec<&str> = people.iter().map(|one| one.address.as_str()).collect();
    all.join(", ")
}

pub(super) fn identities(person: &str, name: &str) -> Vec<Identity> {
    vec![Identity {
        address: format!("{person}@example.org"),
        name: name.to_owned(),
        default: true,
    }]
}

impl TestMail {
    fn letter_of(&mut self, person: &str, draft: &Draft) -> Answer<Message> {
        check_size(draft)?;
        if !draft
            .from
            .eq_ignore_ascii_case(&format!("{person}@example.org"))
        {
            return fault(FaultKind::Denied, "not an address of this person");
        }
        let thread = match &draft.in_reply_to {
            Some(parent) => {
                let letters = &mut self.account(person).letters;
                let found = letters
                    .iter_mut()
                    .find(|one| one.message.header.id == *parent);
                let Some(found) = found else {
                    return missing();
                };
                found.message.header.answered = true;
                Some(found.message.header.thread.clone())
            }
            None => None,
        };
        let drafts = self.account(person).place(Purpose::Drafts);
        let mut message = self.blank(thread, drafts);
        let header = &mut message.header;
        header.subject.clone_from(&draft.subject);
        header.sender.clone_from(&draft.from);
        header.sender_address.clone_from(&draft.from);
        header.recipients = listed(&draft.recipients);
        header.copies = listed(&draft.copies);
        header.preview = draft.text.chars().take(200).collect();
        header.size = draft.text.len() as u64;
        header.read = true;
        header.draft = true;
        message.author = Some(Address::new(draft.from.clone()));
        message.recipients.clone_from(&draft.recipients);
        message.copies.clone_from(&draft.copies);
        message.blind_copies.clone_from(&draft.blind_copies);
        message.text.clone_from(&draft.text);
        Ok(message)
    }

    fn drop_draft(&mut self, person: &str, id: &str) {
        let letters = &mut self.account(person).letters;
        let found = letters
            .iter()
            .position(|one| one.message.header.draft && one.message.header.id == id);
        let Some(at) = found else {
            return;
        };
        let header = letters.remove(at).message.header;
        let mailbox = header.mailboxes.first().cloned().unwrap_or_default();
        self.touched(person, &header.thread, &mailbox);
    }

    pub(super) fn save_draft(
        &mut self,
        person: &str,
        (draft, attached): (&Draft, Vec<String>),
        replaces: Option<&str>,
        key: &str,
    ) -> Answer<String> {
        check_key(key)?;
        if let Some(saved) = self.account(person).draft_keys.get(key) {
            return Ok(saved.clone());
        }
        let message = self.letter_of(person, draft)?;
        let id = self.keep(person, message, attached);
        if let Some(old) = replaces {
            self.drop_draft(person, old);
        }
        let keys = &mut self.account(person).draft_keys;
        keys.insert(key.to_owned(), id.clone());
        Ok(id)
    }

    pub(super) fn send(
        &mut self,
        person: &str,
        (draft, attached): (&Draft, Vec<String>),
        options: &Sending,
    ) -> Answer<Submission> {
        check_key(&options.key)?;
        let account = self.account(person);
        if let Some(id) = account.sent_keys.get(&options.key) {
            let mut outbox = account.outbox.iter();
            let found = outbox.find(|one| one.id == *id);
            return found.cloned().map_or_else(missing, Ok);
        }
        let waiting = account.outbox.iter();
        let waiting = waiting.filter(|one| one.state == State::Waiting).count();
        at_most(waiting + 1, MAX_WAITING)?;
        let now = Timestamp::now().unix_micros() / 1_000_000;
        let undo = i64::from(options.undo_seconds.min(MAX_UNDO_SECONDS));
        let asked = options
            .send_at
            .map_or(now, |at| at.unix_micros() / 1_000_000);
        let send_at = asked.max(now + undo);
        if send_at > now + MAX_AHEAD_SECONDS {
            return fault(FaultKind::Limit, "at most a year ahead");
        }
        let everyone = draft.recipients.iter().chain(&draft.copies);
        let recipients: Vec<Delivery> = everyone
            .chain(&draft.blind_copies)
            .map(|one| Delivery {
                address: one.address.clone(),
                status: "waiting".to_owned(),
                detail: String::new(),
            })
            .collect();
        if recipients.is_empty() {
            return fault(FaultKind::Invalid, "there is no recipient");
        }
        let message = self.letter_of(person, draft)?;
        let id = self.keep(person, message, attached);
        if let Some(old) = &options.replaces {
            self.drop_draft(person, old);
        }
        let submission = Submission {
            id: self.number(),
            state: State::Waiting,
            send_at: Timestamp::from_unix_seconds(send_at),
            subject: draft.subject.clone(),
            recipients,
            error: String::new(),
            draft: Some(id),
        };
        let account = self.account(person);
        account
            .sent_keys
            .insert(options.key.clone(), submission.id.clone());
        account.outbox.push(submission.clone());
        Ok(submission)
    }

    pub(super) fn cancel(&mut self, person: &str, id: &str) -> Answer<()> {
        let outbox = &mut self.account(person).outbox;
        let Some(at) = outbox.iter().position(|one| one.id == id) else {
            return missing();
        };
        if outbox[at].state != State::Waiting {
            return fault(FaultKind::Conflict, "it has been sent");
        }
        outbox.remove(at);
        Ok(())
    }

    pub(super) fn submissions(&mut self, person: &str, ids: &[String]) -> Answer<Vec<Submission>> {
        at_most(ids.len(), MAX_ASKED)?;
        let outbox = self.account(person).outbox.iter();
        Ok(outbox
            .filter(|one| ids.contains(&one.id))
            .cloned()
            .collect())
    }

    pub(super) fn send_of(&mut self, person: &str) {
        let sent = self.account(person).place(Purpose::Sent);
        let mut drafts = Vec::new();
        for one in &mut self.account(person).outbox {
            if one.state != State::Waiting {
                continue;
            }
            one.state = State::Sent;
            for delivery in &mut one.recipients {
                delivery.status = "sent".to_owned();
            }
            drafts.extend(one.draft.take());
        }
        let mut threads = Vec::new();
        for letter in &mut self.account(person).letters {
            let header = &mut letter.message.header;
            if drafts.contains(&header.id) {
                header.draft = false;
                header.mailboxes = vec![sent.clone()];
                threads.push(header.thread.clone());
            }
        }
        for thread in threads {
            self.touched(person, &thread, &sent);
        }
    }

    pub(super) fn set_rules(&mut self, person: &str, rules: &[Rule]) -> Answer<()> {
        at_most(rules.len(), MAX_RULES)?;
        let fits = |rule: &Rule| !rule.contains.is_empty() && rule.contains.len() <= MAX_CONTAINS;
        if !rules.iter().all(fits) {
            return fault(FaultKind::Invalid, "a rule looks for 1 to 200 bytes");
        }
        self.account(person).rules = rules.to_vec();
        Ok(())
    }

    pub(super) fn set_vacation(&mut self, person: &str, vacation: &Vacation) -> Answer<()> {
        at_most(vacation.text.len(), MAX_WORDS)?;
        self.account(person).vacation = vacation.clone();
        Ok(())
    }

    pub(super) fn set_signature(&mut self, person: &str, signature: &str) -> Answer<()> {
        at_most(signature.len(), MAX_WORDS)?;
        signature.clone_into(&mut self.account(person).signature);
        Ok(())
    }
}
