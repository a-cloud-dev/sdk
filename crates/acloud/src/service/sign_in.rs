use super::connection::Connection;
use super::outward::Failure;
use super::step::answered;
use super::waiting::Waiting;
use crate::error::ErrorKind;
use crate::{Error, host};

/// How a server is told a key: the answer to `AUTH` in SMTP and to
/// `AUTHENTICATE` in IMAP.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignIn<'a> {
    /// `PLAIN` for this user name: the only answer, sent after the server asked.
    Plain(&'a str),
    /// The second answer of `LOGIN`, after you sent the user name in Base64.
    Login,
}

const LONGEST_USER: usize = 320;
const NO_USER: &str = "a user name is one line of 1 to 320 bytes";
const NOT_ASKED: &str = "a key is sent once on a connection with Trust::Verified, right after \
    the server asked for the answer to AUTH or AUTHENTICATE, with every answer before it read";
const NOT_SET: &str = "no key with this name is set for this server";

/// Whether a.cloud signs in with this user name.
pub(crate) fn is_user(name: &str) -> bool {
    (1..=LONGEST_USER).contains(&name.len()) && !name.chars().any(char::is_control)
}

fn refused(reason: String) -> Error {
    match reason.as_str() {
        "denied" => Failure::Denied.into(),
        "limit" => Failure::Limit.into(),
        "invalid" => Error::new(ErrorKind::Invalid, NOT_ASKED),
        "missing" => Error::new(ErrorKind::NotFound, NOT_SET),
        _ => Failure::Unavailable(reason).into(),
    }
}

impl Connection {
    /// Signs in to another server with a key set for it by
    /// [`secrets::set_mine`](crate::secrets::set_mine) or
    /// [`secrets::set_for`](crate::secrets::set_for). a.cloud writes the whole
    /// line, so you never see the key.
    ///
    /// Read the greeting of the server, send the command yourself and read the
    /// question. Before that only greetings such as `EHLO` or `CAPABILITY` may be
    /// sent, one at a time, and the whole answer to each has to be read before the
    /// next. Afterwards read whether the server took the key.
    pub fn send_secret(&mut self, name: &str, form: SignIn<'_>) -> Waiting<'_, ()> {
        let name = name.to_owned();
        let user = match form {
            SignIn::Plain(user) => Some(user.to_owned()),
            SignIn::Login => None,
        };
        Waiting::new(async move {
            if user.as_deref().is_some_and(|user| !is_user(user)) {
                return Err(Error::new(ErrorKind::Invalid, NO_USER));
            }
            let form = user.as_deref().map_or(SignIn::Login, SignIn::Plain);
            let asked = host::part_send_secret(self.number, &name, form);
            answered(asked).await.map(drop).map_err(refused)
        })
    }
}
