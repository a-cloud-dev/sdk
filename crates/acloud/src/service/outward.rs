use std::future::poll_fn;
use std::task::Poll;

use super::connection::Connection;
use super::hall;
use super::waiting::Waiting;
use crate::error::ErrorKind;
use crate::{Error, Result, host};

/// Whose certificate an encrypted connection to another server takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trust {
    /// Any certificate, also one that nobody vouches for. Nobody who only listens
    /// can read along, but somebody in between could pretend to be the server.
    Any,
    /// Only a valid certificate for the name that was connected to.
    Verified,
}

/// Why the server did not connect or look something up.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Failure {
    Denied,
    Invalid,
    Missing,
    Limit,
    Unavailable(String),
}

const DENIED: &str = "this is not named in plugin.toml or was not allowed";
const INVALID: &str = "this is not a name on the internet";
const MISSING: &str = "no server has this name";
const LIMIT: &str = "too much of this is going on at once";

impl From<Failure> for Error {
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::Denied => Self::new(ErrorKind::Denied, DENIED),
            Failure::Invalid => Self::new(ErrorKind::Invalid, INVALID),
            Failure::Missing => Self::new(ErrorKind::NotFound, MISSING),
            Failure::Limit => Self::new(ErrorKind::Limit, LIMIT),
            Failure::Unavailable(reason) => Self::new(ErrorKind::Unavailable, reason),
        }
    }
}

/// Connects to a server on the internet. `reach` is a name under `[connects]` in
/// `plugin.toml` that lists the port and the server.
///
/// It fails with [`ErrorKind::NotFound`] if no server has this name and with
/// [`ErrorKind::Unavailable`] if it cannot be reached now. Your own network is
/// never reached.
pub fn connect(reach: &str, server: &str, port: u16) -> Waiting<'static, Connection> {
    open(reach, server, port, None)
}

/// Like [`connect`] and encrypted from the first byte.
pub fn connect_secure(
    reach: &str,
    server: &str,
    port: u16,
    trust: Trust,
) -> Waiting<'static, Connection> {
    open(reach, server, port, Some(trust))
}

fn open(
    reach: &str,
    server: &str,
    port: u16,
    encrypted: Option<Trust>,
) -> Waiting<'static, Connection> {
    let (reach, server) = (reach.to_owned(), server.to_owned());
    Waiting::new(async move {
        let number = host::part_connect(&reach, &server, port, encrypted);
        hall::enter(number);
        let mut connection = Connection::outward(number);
        connection.peer = opened(number).await?;
        Ok(connection)
    })
}

async fn opened(number: u64) -> Result<String> {
    let opened = poll_fn(|context| {
        hall::poll(number, context.waker(), |line| match line.opening.take() {
            Some(opening) => Poll::Ready(opening),
            None => Poll::Pending,
        })
    });
    Ok(opened.await?)
}
