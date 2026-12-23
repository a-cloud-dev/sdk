use std::collections::BTreeSet;

use super::{Answer, FaultKind, TestMail, at_most, fault, missing};
use crate::mail::{Mailbox, Marks, Purpose, Selection};

const MAX_SELECTED: usize = 500;
const MAX_NAME: usize = 200;

enum Then<'a> {
    Mark(&'a Marks),
    Move(&'a str),
    Remove,
}

impl TestMail {
    pub(super) fn create_mailbox(&mut self, person: &str, name: &str) -> Answer<Mailbox> {
        if name.is_empty() || name.len() > MAX_NAME {
            return fault(FaultKind::Invalid, "the name is empty or too long");
        }
        if self
            .account(person)
            .mailboxes
            .iter()
            .any(|one| one.1 == name)
        {
            return fault(FaultKind::Conflict, "the name is taken");
        }
        let made = (self.number(), name.to_owned(), Purpose::Other);
        let seq = self.last;
        let account = self.account(person);
        account.mailboxes.push(made.clone());
        account.mailboxes_changed = seq;
        Ok(account.listed(&made))
    }

    /// Renames with a name, deletes with its messages without one.
    pub(super) fn change_mailbox(
        &mut self,
        person: &str,
        id: &str,
        name: Option<&str>,
    ) -> Answer<()> {
        self.number();
        let seq = self.last;
        let account = self.account(person);
        let Some(at) = account.mailboxes.iter().position(|one| one.0 == id) else {
            return missing();
        };
        if account.mailboxes[at].2 != Purpose::Other {
            return fault(FaultKind::Invalid, "this mailbox always stays as it is");
        }
        match name {
            Some(name) => account.mailboxes[at].1 = name.to_owned(),
            None => {
                account.mailboxes.remove(at);
                account.letters.retain(|one| one.mailbox() != id);
            }
        }
        account.mailboxes_changed = seq;
        Ok(())
    }

    fn selected(&mut self, person: &str, wanted: &Selection) -> Answer<Vec<String>> {
        at_most(wanted.threads.len() + wanted.messages.len(), MAX_SELECTED)?;
        let letters = &self.account(person).letters;
        let chosen = letters.iter().filter(|one| {
            let header = &one.message.header;
            let in_thread = wanted.threads.contains(&header.thread)
                && wanted.mailbox.as_ref().is_none_or(|id| one.mailbox() == id);
            in_thread || wanted.messages.contains(&header.id)
        });
        Ok(chosen.map(|one| one.message.header.id.clone()).collect())
    }

    fn apply(&mut self, person: &str, wanted: &Selection, then: &Then) -> Answer<()> {
        let chosen = self.selected(person, wanted)?;
        let trash = self.account(person).place(Purpose::Trash);
        let mut changed = BTreeSet::new();
        let mut gone = Vec::new();
        for letter in &mut self.account(person).letters {
            let header = &mut letter.message.header;
            if !chosen.contains(&header.id) {
                continue;
            }
            let thread = header.thread.clone();
            let from = header.mailboxes.first().cloned().unwrap_or_default();
            changed.insert((thread.clone(), from.clone()));
            match then {
                Then::Mark(marks) => {
                    header.read = marks.read.unwrap_or(header.read);
                    header.starred = marks.starred.unwrap_or(header.starred);
                    let removed = |label: &String| {
                        let mut all = marks.remove_labels.iter();
                        all.any(|one| one.eq_ignore_ascii_case(label))
                    };
                    header.labels.retain(|label| !removed(label));
                    for label in &marks.add_labels {
                        let label = label.to_lowercase();
                        if !header.labels.contains(&label) {
                            header.labels.push(label);
                        }
                    }
                }
                Then::Move(to) => {
                    header.mailboxes = vec![(*to).to_owned()];
                    changed.insert((thread, (*to).to_owned()));
                }
                Then::Remove if from == trash => gone.push(header.id.clone()),
                Then::Remove => {
                    header.mailboxes = vec![trash.clone()];
                    changed.insert((thread, trash.clone()));
                }
            }
        }
        let letters = &mut self.account(person).letters;
        letters.retain(|one| !gone.contains(&one.message.header.id));
        for (thread, mailbox) in changed {
            self.touched(person, &thread, &mailbox);
        }
        Ok(())
    }

    pub(super) fn mark(&mut self, person: &str, wanted: &Selection, marks: &Marks) -> Answer<()> {
        self.apply(person, wanted, &Then::Mark(marks))
    }

    pub(super) fn move_to(&mut self, person: &str, wanted: &Selection, to: &str) -> Answer<()> {
        if !self.account(person).mailboxes.iter().any(|one| one.0 == to) {
            return missing();
        }
        self.apply(person, wanted, &Then::Move(to))
    }

    pub(super) fn remove(&mut self, person: &str, wanted: &Selection) -> Answer<()> {
        self.apply(person, wanted, &Then::Remove)
    }
}
