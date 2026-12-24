//! What sending mail needs from the server.

use super::native::{Answer, not_offered, with};
use crate::mail::{Draft, Identity, Sending, Submission};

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
    mail_identities() -> Vec<Identity>;
    mail_send(draft: &Draft, options: &Sending) -> Submission;
    mail_cancel(id: &str) -> ();
    mail_submissions(ids: &[String]) -> Vec<Submission>;
}
