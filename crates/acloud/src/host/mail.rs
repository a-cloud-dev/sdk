//! What mail needs from the server.

use super::native::{Answer, not_offered, with};
use crate::blobs::Blob;
use crate::mail::{
    Address, Changes, Draft, Drawing, Header, Identity, Mailbox, Marks, Message, Query, Rule,
    Selection, Sending, Submission, ThreadPage, Vacation,
};

macro_rules! mail {
    ($($name:ident($($argument:ident: $type:ty),*) -> $answer:ty;)*) => {
        /// Stands in for the mail of the server. See `acloud::testing`.
        pub trait Mailing {
            $(
                fn $name(&mut self, $($argument: $type),*) -> Answer<$answer> {
                    $(let _ = $argument;)*
                    not_offered()
                }
            )*
        }

        $(
            pub(crate) fn $name($($argument: $type),*) -> Answer<$answer> {
                with(($($argument,)*), |host| match host.mail() {
                    Some(mail) => mail.$name($($argument),*),
                    None => not_offered(),
                })
            }
        )*
    };
}

mail! {
    mail_mailboxes() -> Vec<Mailbox>;
    mail_create_mailbox(name: &str) -> Mailbox;
    mail_rename_mailbox(id: &str, name: &str) -> ();
    mail_delete_mailbox(id: &str) -> ();
    mail_labels() -> Vec<String>;
    mail_threads(query: &Query, after: Option<&str>, limit: u32) -> ThreadPage;
    mail_headers(threads: &[String]) -> Vec<Header>;
    mail_messages(ids: &[String]) -> Vec<Message>;
    mail_open_part(message: &str, index: u32) -> Blob;
    mail_source(message: &str) -> Blob;
    mail_display(message: &str) -> Drawing;
    mail_recent_people(text: &str, limit: u32) -> Vec<Address>;
    mail_changes_since(token: Option<&str>, limit: u32) -> Changes;
    mail_mark(wanted: &Selection, marks: &Marks) -> ();
    mail_move(wanted: &Selection, mailbox: &str) -> ();
    mail_remove(wanted: &Selection) -> ();
    mail_identities() -> Vec<Identity>;
    mail_save_draft(draft: &Draft, replaces: Option<&str>, key: &str) -> String;
    mail_send(draft: &Draft, options: &Sending) -> Submission;
    mail_cancel(id: &str) -> ();
    mail_submissions(ids: &[String]) -> Vec<Submission>;
    mail_rules() -> Vec<Rule>;
    mail_set_rules(rules: &[Rule]) -> ();
    mail_vacation() -> Vacation;
    mail_set_vacation(vacation: &Vacation) -> ();
    mail_signature() -> String;
    mail_set_signature(signature: &str) -> ();
}
