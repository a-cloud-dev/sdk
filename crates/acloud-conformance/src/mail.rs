//! Sending mail is not part of what the runtime is checked against: every call
//! answers that it is not there.

use crate::host::Journal;
use crate::host::bindings::acloud::platform::{mail_submission, types};

type Answer<T> = Result<T, types::Error>;

impl mail_submission::Host for Journal {
    fn identities(&mut self) -> Answer<Vec<mail_submission::Identity>> {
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
