//! The answers to the plugin. Only a person has mail.

use super::{Answer, FaultKind, at_most, fault, missing, post, reading};
use crate::blobs::Blob;
use crate::host::Mailing;
use crate::mail::{
    Address, Changes, Content, Draft, Drawing, Header, Identity, Mailbox, Marks, Message, Query,
    Rule, Selection, Sending, Submission, ThreadPage, Vacation,
};
use crate::testing::stand_ins::{Local, StandIns};

const MAX_ATTACHMENTS: usize = 20;
const MAX_ATTACHED: u64 = 20 * 1024 * 1024;

impl StandIns {
    fn owner(&self) -> Answer<String> {
        if self.background {
            return fault(FaultKind::Denied, "only a person has mail");
        }
        Ok(self.acting.clone())
    }

    fn attached_to(&mut self, draft: &Draft) -> Answer<Vec<String>> {
        at_most(draft.attachments.len(), MAX_ATTACHMENTS)?;
        let mut blobs = Vec::new();
        let mut size = 0;
        for wanted in &draft.attachments {
            let blob = match &wanted.content {
                Content::Blob(id) => {
                    let mut held = self.blobs.iter();
                    let found = held.find(|one| one.blob.id == *id);
                    found.map_or_else(missing, |one| Ok(one.blob.clone()))?
                }
                Content::Part { message, index } => self.open_mail_part(message, *index)?,
            };
            size += blob.size;
            if size > MAX_ATTACHED {
                return fault(FaultKind::Limit, "attachments are 20 MiB at most");
            }
            blobs.push(blob.id);
        }
        Ok(blobs)
    }
}

macro_rules! own {
    ($($name:ident($($argument:ident: $type:ty),*) -> $answer:ty
        = |$held:ident, $person:ident| $work:expr;)*) => {$(
        fn $name(&mut self, $($argument: $type),*) -> Answer<$answer> {
            let mut $held = self.0.borrow_mut();
            let $person = $held.owner()?;
            $work
        }
    )*};
}

impl Mailing for Local {
    own! {
        mail_mailboxes() -> Vec<Mailbox> = |held, person| {
            let account = held.mail.account(&person);
            Ok(account.mailboxes.iter().map(|one| account.listed(one)).collect())
        };
        mail_create_mailbox(name: &str) -> Mailbox
            = |held, person| held.mail.create_mailbox(&person, name);
        mail_rename_mailbox(id: &str, name: &str) -> ()
            = |held, person| held.mail.change_mailbox(&person, id, Some(name));
        mail_delete_mailbox(id: &str) -> ()
            = |held, person| held.mail.change_mailbox(&person, id, None);
        mail_labels() -> Vec<String> = |held, person| {
            let letters = held.mail.account(&person).letters.iter();
            let labels = letters.flat_map(|one| one.message.header.labels.clone());
            let labels: std::collections::BTreeSet<String> = labels.collect();
            Ok(labels.into_iter().collect())
        };
        mail_threads(query: &Query, after: Option<&str>, limit: u32) -> ThreadPage
            = |held, person| reading::threads(held.mail.account(&person), query, after, limit);
        mail_headers(threads: &[String]) -> Vec<Header>
            = |held, person| reading::headers(held.mail.account(&person), threads);
        mail_messages(ids: &[String]) -> Vec<Message>
            = |held, person| reading::messages(held.mail.account(&person), ids);
        mail_open_part(message: &str, index: u32) -> Blob
            = |held, _person| held.open_mail_part(message, index);
        mail_source(message: &str) -> Blob = |held, _person| held.mail_source_of(message);
        mail_display(message: &str) -> Drawing
            = |held, person| reading::drawing(held.mail.account(&person), message);
        mail_recent_people(text: &str, limit: u32) -> Vec<Address> = |held, person| {
            Ok(reading::recent_people(held.mail.account(&person), text, limit))
        };
        mail_changes_since(token: Option<&str>, limit: u32) -> Changes = |held, person| {
            let now = held.mail.last;
            reading::changes(held.mail.account(&person), now, token, limit)
        };
        mail_mark(wanted: &Selection, marks: &Marks) -> ()
            = |held, person| held.mail.mark(&person, wanted, marks);
        mail_move(wanted: &Selection, mailbox: &str) -> ()
            = |held, person| held.mail.move_to(&person, wanted, mailbox);
        mail_remove(wanted: &Selection) -> ()
            = |held, person| held.mail.remove(&person, wanted);
        mail_identities() -> Vec<Identity> = |held, person| {
            held.mail.account(&person);
            let mut people = held.people.iter();
            let name = people.find(|one| one.id == person);
            let name = name.map_or(person.as_str(), |one| one.name.as_str());
            Ok(post::identities(&person, name))
        };
        mail_save_draft(draft: &Draft, replaces: Option<&str>, key: &str) -> String
            = |held, person| {
                let attached = held.attached_to(draft)?;
                held.mail.save_draft(&person, (draft, attached), replaces, key)
            };
        mail_send(draft: &Draft, options: &Sending) -> Submission = |held, person| {
            let attached = held.attached_to(draft)?;
            held.mail.send(&person, (draft, attached), options)
        };
        mail_cancel(id: &str) -> () = |held, person| held.mail.cancel(&person, id);
        mail_submissions(ids: &[String]) -> Vec<Submission>
            = |held, person| held.mail.submissions(&person, ids);
        mail_rules() -> Vec<Rule>
            = |held, person| Ok(held.mail.account(&person).rules.clone());
        mail_set_rules(rules: &[Rule]) -> ()
            = |held, person| held.mail.set_rules(&person, rules);
        mail_vacation() -> Vacation
            = |held, person| Ok(held.mail.account(&person).vacation.clone());
        mail_set_vacation(vacation: &Vacation) -> ()
            = |held, person| held.mail.set_vacation(&person, vacation);
        mail_signature() -> String
            = |held, person| Ok(held.mail.account(&person).signature.clone());
        mail_set_signature(signature: &str) -> ()
            = |held, person| held.mail.set_signature(&person, signature);
    }
}
