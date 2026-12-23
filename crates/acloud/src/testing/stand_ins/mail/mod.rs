//! Mail in memory. It follows the limits of the server; nothing leaves the test.

mod organize;
mod post;
mod reading;
mod serve;

use std::collections::BTreeMap;

use crate::Timestamp;
use crate::host::{Fault, FaultKind};
use crate::mail::{
    Action, Address, Header, Mailbox, Message, Part, Purpose, Rule, RuleField, Submission, Vacation,
};

use super::StandIns;

type Answer<T> = Result<T, Fault>;

fn fault<T>(kind: FaultKind, message: &str) -> Answer<T> {
    Err(Fault::new(kind, message))
}

fn missing<T>() -> Answer<T> {
    fault(FaultKind::NotFound, "")
}

fn at_most(found: usize, most: usize) -> Answer<()> {
    if found > most {
        return fault(FaultKind::Limit, "too many at once");
    }
    Ok(())
}

struct Letter {
    message: Message,
    /// The blobs behind the parts of the message.
    attached: Vec<String>,
}

impl Letter {
    fn mailbox(&self) -> &str {
        self.message
            .header
            .mailboxes
            .first()
            .map_or("", String::as_str)
    }
}

#[derive(Default)]
struct Account {
    mailboxes: Vec<(String, String, Purpose)>,
    letters: Vec<Letter>,
    /// Which conversation changed in which mailbox, in order.
    log: Vec<(u64, String, String)>,
    mailboxes_changed: u64,
    outbox: Vec<Submission>,
    sent_keys: BTreeMap<String, String>,
    draft_keys: BTreeMap<String, String>,
    rules: Vec<Rule>,
    vacation: Vacation,
    signature: String,
}

impl Account {
    fn place(&self, purpose: Purpose) -> String {
        let mut all = self.mailboxes.iter();
        let found = all.find(|(_, _, one)| *one == purpose);
        found.map(|(id, _, _)| id.clone()).unwrap_or_default()
    }

    fn listed(&self, (id, name, purpose): &(String, String, Purpose)) -> Mailbox {
        let inside = self.letters.iter().filter(|letter| letter.mailbox() == id);
        let unread = inside.clone().filter(|letter| !letter.message.header.read);
        Mailbox {
            id: id.clone(),
            name: name.clone(),
            purpose: *purpose,
            total: inside.count() as u64,
            unread: unread.count() as u64,
        }
    }
}

/// What the mail stand-in holds, under `stand_ins().mail`. Every person has the
/// usual mailboxes and the address `<id>@example.org`.
#[derive(Default)]
pub struct TestMail {
    accounts: BTreeMap<String, Account>,
    last: u64,
}

impl TestMail {
    fn number(&mut self) -> String {
        self.last += 1;
        self.last.to_string()
    }

    fn account(&mut self, person: &str) -> &mut Account {
        if !self.accounts.contains_key(person) {
            let names = [
                ("INBOX", Purpose::Inbox),
                ("Drafts", Purpose::Drafts),
                ("Sent", Purpose::Sent),
                ("Archive", Purpose::Archive),
                ("Junk", Purpose::Junk),
                ("Trash", Purpose::Trash),
            ];
            let mailboxes = names
                .map(|(name, purpose)| (self.number(), name.to_owned(), purpose))
                .into();
            let account = Account {
                mailboxes,
                ..Account::default()
            };
            self.accounts.insert(person.to_owned(), account);
        }
        self.accounts.entry(person.to_owned()).or_default()
    }

    fn touched(&mut self, person: &str, thread: &str, mailbox: &str) {
        self.last += 1;
        let entry = (self.last, thread.to_owned(), mailbox.to_owned());
        self.account(person).log.push(entry);
    }

    fn blank(&mut self, thread: Option<String>, mailbox: String) -> Message {
        let id = self.number();
        let header = Header {
            thread: thread.unwrap_or_else(|| id.clone()),
            id,
            mailboxes: vec![mailbox],
            subject: String::new(),
            sender: String::new(),
            sender_address: String::new(),
            recipients: String::new(),
            copies: String::new(),
            labels: Vec::new(),
            read: false,
            starred: false,
            draft: false,
            answered: false,
            preview: String::new(),
            has_attachments: false,
            size: 0,
            at: Timestamp::now(),
        };
        Message {
            header,
            message_id: None,
            author: None,
            reply_to: Vec::new(),
            recipients: Vec::new(),
            copies: Vec::new(),
            blind_copies: Vec::new(),
            text: String::new(),
            html: None,
            parts: Vec::new(),
            truncated: false,
        }
    }

    fn keep(&mut self, person: &str, message: Message, attached: Vec<String>) -> String {
        let header = &message.header;
        let (id, thread) = (header.id.clone(), header.thread.clone());
        let mailbox = header.mailboxes.first().cloned().unwrap_or_default();
        let letter = Letter { message, attached };
        self.account(person).letters.push(letter);
        self.touched(person, &thread, &mailbox);
        id
    }

    /// A new message for `person`, sorted by their rules. Answers its id.
    pub fn receive(&mut self, person: &str, from: &str, subject: &str, text: &str) -> String {
        let account = self.account(person);
        let inbox = account.place(Purpose::Inbox);
        let mut message = self.blank(None, inbox);
        let to = format!("{person}@example.org");
        let header = &mut message.header;
        header.subject = subject.to_owned();
        header.sender = from.to_owned();
        header.sender_address = from.to_owned();
        header.recipients.clone_from(&to);
        header.preview = text.chars().take(200).collect();
        header.size = text.len() as u64;
        message.author = Some(Address::new(from));
        message.recipients = vec![Address::new(to.clone())];
        message.text = text.to_owned();
        for rule in self
            .account(person)
            .rules
            .iter()
            .filter(|rule| rule.enabled)
        {
            let looked_at = match rule.field {
                RuleField::Sender => from,
                RuleField::Recipient => &to,
                RuleField::Subject => subject,
            };
            if !looked_at
                .to_lowercase()
                .contains(&rule.contains.to_lowercase())
            {
                continue;
            }
            match &rule.action {
                Action::MoveTo(mailbox) => message.header.mailboxes = vec![mailbox.clone()],
                Action::MarkRead => message.header.read = true,
                Action::Star => message.header.starred = true,
            }
        }
        self.keep(person, message, Vec::new())
    }

    /// Delivers what waits to be sent.
    pub fn send_waiting(&mut self) {
        let people: Vec<String> = self.accounts.keys().cloned().collect();
        for person in people {
            self.send_of(&person);
        }
    }
}

impl StandIns {
    /// Puts an attachment on a message of the mail stand-in.
    pub fn add_mail_attachment(
        &mut self,
        person: &str,
        message: &str,
        name: &str,
        media_type: &str,
        content: &[u8],
    ) {
        let blob = self.new_blob(name, media_type, content.to_vec());
        let letters = &mut self.mail.account(person).letters;
        let Some(letter) = letters
            .iter_mut()
            .find(|one| one.message.header.id == message)
        else {
            return;
        };
        letter.message.header.has_attachments = true;
        letter.message.parts.push(Part {
            index: u32::try_from(letter.attached.len()).unwrap_or(u32::MAX),
            name: blob.name,
            media_type: blob.media_type,
            size: blob.size,
            content_id: None,
            inline: false,
        });
        letter.attached.push(blob.id);
    }
}
