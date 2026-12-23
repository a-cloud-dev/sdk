//! Mail is not part of what the runtime is checked against: every call answers
//! that it is not there.

use crate::host::Journal;
use crate::host::bindings::acloud::platform::{mail, mail_delivery, mail_submission, types};

type Answer<T> = Result<T, types::Error>;

impl mail::Host for Journal {
    fn mailboxes(&mut self) -> Answer<Vec<mail::Mailbox>> {
        Err(types::Error::Unavailable)
    }

    fn create_mailbox(&mut self, _: String) -> Answer<mail::Mailbox> {
        Err(types::Error::Unavailable)
    }

    fn rename_mailbox(&mut self, _: String, _: String) -> Answer<()> {
        Err(types::Error::Unavailable)
    }

    fn delete_mailbox(&mut self, _: String) -> Answer<()> {
        Err(types::Error::Unavailable)
    }

    fn labels(&mut self) -> Answer<Vec<String>> {
        Err(types::Error::Unavailable)
    }

    fn threads(&mut self, _: mail::Query, _: Option<String>, _: u32) -> Answer<mail::ThreadPage> {
        Err(types::Error::Unavailable)
    }

    fn thread_headers(&mut self, _: Vec<String>) -> Answer<Vec<mail::Header>> {
        Err(types::Error::Unavailable)
    }

    fn messages(&mut self, _: Vec<String>) -> Answer<Vec<mail::Message>> {
        Err(types::Error::Unavailable)
    }

    fn open_part(&mut self, _: String, _: u32) -> Answer<types::Blob> {
        Err(types::Error::Unavailable)
    }

    fn display(&mut self, _: String) -> Answer<mail::Drawing> {
        Err(types::Error::Unavailable)
    }

    fn source(&mut self, _: String) -> Answer<types::Blob> {
        Err(types::Error::Unavailable)
    }

    fn recent_people(&mut self, _: String, _: u32) -> Answer<Vec<mail::Address>> {
        Err(types::Error::Unavailable)
    }

    fn changes_since(&mut self, _: Option<String>, _: u32) -> Answer<mail::Changes> {
        Err(types::Error::Unavailable)
    }

    fn mark(&mut self, _: mail::Selection, _: mail::Marks) -> Answer<()> {
        Err(types::Error::Unavailable)
    }

    fn move_to(&mut self, _: mail::Selection, _: String) -> Answer<()> {
        Err(types::Error::Unavailable)
    }

    fn remove(&mut self, _: mail::Selection) -> Answer<()> {
        Err(types::Error::Unavailable)
    }
}

impl mail_submission::Host for Journal {
    fn identities(&mut self) -> Answer<Vec<mail_submission::Identity>> {
        Err(types::Error::Unavailable)
    }

    fn save_draft(
        &mut self,
        _: mail_submission::Draft,
        _: Option<String>,
        _: String,
    ) -> Answer<String> {
        Err(types::Error::Unavailable)
    }

    fn send(
        &mut self,
        _: mail_submission::Draft,
        _: mail_submission::SendOptions,
    ) -> Answer<mail_submission::Submission> {
        Err(types::Error::Unavailable)
    }

    fn cancel(&mut self, _: String) -> Answer<()> {
        Err(types::Error::Unavailable)
    }

    fn submissions(&mut self, _: Vec<String>) -> Answer<Vec<mail_submission::Submission>> {
        Err(types::Error::Unavailable)
    }
}

impl mail_delivery::Host for Journal {
    fn get_rules(&mut self) -> Answer<Vec<mail_delivery::Rule>> {
        Err(types::Error::Unavailable)
    }

    fn set_rules(&mut self, _: Vec<mail_delivery::Rule>) -> Answer<()> {
        Err(types::Error::Unavailable)
    }

    fn get_vacation(&mut self) -> Answer<mail_delivery::Vacation> {
        Err(types::Error::Unavailable)
    }

    fn set_vacation(&mut self, _: mail_delivery::Vacation) -> Answer<()> {
        Err(types::Error::Unavailable)
    }

    fn get_signature(&mut self) -> Answer<String> {
        Err(types::Error::Unavailable)
    }

    fn set_signature(&mut self, _: String) -> Answer<()> {
        Err(types::Error::Unavailable)
    }
}
