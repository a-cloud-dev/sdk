use std::future::poll_fn;
use std::task::Poll;

use super::hall::{self, Line};
use super::outward::Trust;
use super::waiting::Waiting;
use crate::error::ErrorKind;
use crate::{Error, Result, host};

const REPEATED_KEY: &str = "the server repeated the key, so a.cloud ended the connection";
const LINE: usize = 8 * 1024;
const MOST: usize = 1024 * 1024;
const PIECE: usize = 32 * 1024;

/// One connection to a port of the plugin, or from it to another server. It is
/// closed when this is dropped.
pub struct Connection {
    pub(super) number: u64,
    pub(super) peer: String,
    is_outward: bool,
}

/// What a connection hears next.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Heard {
    /// The other side sent a line.
    Line(String),
    /// A name this connection listens to was told something.
    Told(String),
    /// Something may have been told that did not arrive: read the state again.
    Missed,
}

/// Who signed in on a connection. Give it to [`Step::by`](super::Step::by).
#[derive(Clone, Debug)]
pub struct SignedIn {
    pub(super) connection: u64,
    id: String,
}

impl SignedIn {
    /// The id of the person, as `me()` gives it in a step.
    pub fn id(&self) -> &str {
        &self.id
    }
}

fn ended(line: &Line) -> Error {
    if line.has_repeated_key {
        return Error::new(ErrorKind::Denied, REPEATED_KEY);
    }
    Error::new(ErrorKind::Unavailable, "the connection has ended")
}

fn too_long(limit: usize) -> Error {
    Error::new(
        ErrorKind::Limit,
        format!("this is longer than {limit} bytes"),
    )
}

/// The next line in the buffer. One that is too long is skipped to its end, so
/// that its rest is never taken for a line of its own.
fn cut_line(line: &mut Line, limit: usize) -> Option<Result<String>> {
    loop {
        let end = line.buffer.iter().position(|byte| *byte == b'\n');
        if line.is_skipping {
            let Some(end) = end else {
                line.buffer.clear();
                return None;
            };
            line.buffer.drain(..=end);
            line.is_skipping = false;
            continue;
        }
        let length = end.unwrap_or(line.buffer.len());
        if length > limit.saturating_add(1) {
            line.is_skipping = true;
            return Some(Err(too_long(limit)));
        }
        let mut found: Vec<u8> = line.buffer.drain(..=end?).collect();
        found.pop();
        if found.last() == Some(&b'\r') {
            found.pop();
        }
        if found.len() > limit {
            return Some(Err(too_long(limit)));
        }
        return Some(Ok(String::from_utf8_lossy(&found).into_owned()));
    }
}

fn cut_bytes(line: &mut Line, count: usize) -> Option<Vec<u8>> {
    (line.buffer.len() >= count).then(|| line.buffer.drain(..count).collect())
}

impl Connection {
    pub(super) fn new(number: u64, peer: String) -> Self {
        Self {
            number,
            peer,
            is_outward: false,
        }
    }

    /// One that is being opened to another server.
    pub(super) fn outward(number: u64) -> Self {
        Self {
            number,
            peer: String::new(),
            is_outward: true,
        }
    }

    /// The address of the other side.
    pub fn peer(&self) -> &str {
        &self.peer
    }

    /// Looks for something in what has arrived and asks for more until it is there. A read that begins something
    /// new ends when the server is about to stop.
    async fn read<T>(
        &mut self,
        begins: bool,
        mut look: impl FnMut(&mut Line) -> Option<Result<T>>,
    ) -> Result<Option<T>> {
        let number = self.number;
        poll_fn(|context| {
            let mut wants_more = false;
            let found = hall::poll(number, context.waker(), |line| {
                if let Some(found) = look(line) {
                    return Poll::Ready(found.map(Some));
                }
                let is_done = begins && line.is_leaving && line.buffer.is_empty();
                if line.has_repeated_key {
                    return Poll::Ready(Err(ended(line)));
                }
                if line.has_ended || is_done {
                    return Poll::Ready(Ok(None));
                }
                wants_more = !std::mem::replace(&mut line.is_asked, true);
                Poll::Pending
            });
            if wants_more {
                host::part_receive(number);
            }
            found
        })
        .await
    }

    /// The next line without its end, `None` once the other side has gone or the
    /// server is about to stop. At most 8 KiB, a longer one is an error.
    /// [`ErrorKind::Denied`] says that the other side sent back the key of
    /// [`send_secret`](Self::send_secret) and was cut off.
    pub fn line(&mut self) -> Waiting<'_, Option<String>> {
        self.line_up_to(LINE)
    }

    /// Like [`line`](Self::line) with another limit, at most 1 MiB.
    pub fn line_up_to(&mut self, limit: usize) -> Waiting<'_, Option<String>> {
        let limit = limit.min(MOST);
        Waiting::new(self.read(true, move |line| cut_line(line, limit)))
    }

    /// Exactly this many bytes, at most 1 MiB at once. `None` if the other side
    /// goes before.
    pub fn bytes(&mut self, count: usize) -> Waiting<'_, Option<Vec<u8>>> {
        Waiting::new(async move {
            if count > MOST {
                return Err(too_long(MOST));
            }
            self.read(false, |line| cut_bytes(line, count).map(Ok))
                .await
        })
    }

    /// The next line or the next thing told to a name this connection
    /// [listens](Self::listen) to.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Waiting<'_, Option<Heard>> {
        Waiting::new(self.read(true, |line| {
            if std::mem::take(&mut line.has_missed) {
                return Some(Ok(Heard::Missed));
            }
            if let Some(text) = line.news.pop_front() {
                return Some(Ok(Heard::Told(text)));
            }
            cut_line(line, LINE).map(|found| found.map(Heard::Line))
        }))
    }

    /// Sends text or bytes and waits until the other side has taken them.
    pub fn send(&mut self, data: impl AsRef<[u8]>) -> Waiting<'_, ()> {
        let data = data.as_ref().to_vec();
        Waiting::new(async move {
            for piece in data.chunks(PIECE) {
                hall::with(self.number, |line| line.is_sent = false);
                host::part_send(self.number, piece);
                self.until(|line| line.is_sent.then_some(())).await?;
            }
            Ok(())
        })
    }

    async fn until<T>(&mut self, mut look: impl FnMut(&mut Line) -> Option<T>) -> Result<T> {
        let number = self.number;
        poll_fn(|context| {
            hall::poll(number, context.waker(), |line| match look(line) {
                Some(found) => Poll::Ready(Ok(found)),
                None if line.has_ended => Poll::Ready(Err(ended(line))),
                None => Poll::Pending,
            })
        })
        .await
    }

    /// Encrypts the connection from here on. `last` is the last plain answer,
    /// such as "go ahead". What the other side sent before the switch is thrown
    /// away, so nobody can put a command in front of the encryption.
    pub fn secure(&mut self, last: impl AsRef<[u8]>) -> Waiting<'_, ()> {
        let last = last.as_ref().to_vec();
        Waiting::new(async move {
            self.forget_plain();
            host::part_secure(self.number, &last);
            self.until(|line| line.is_secured.then_some(())).await
        })
    }

    /// Encrypts a connection to another server from here on, after that server
    /// agreed. What it sent before the switch is thrown away. If this fails the
    /// connection has ended.
    pub fn encrypt(&mut self, trust: Trust) -> Waiting<'_, ()> {
        Waiting::new(async move {
            self.forget_plain();
            host::part_encrypt(self.number, trust);
            self.until(|line| line.is_secured.then_some(())).await
        })
    }

    fn forget_plain(&self) {
        hall::with(self.number, |line| {
            line.buffer.clear();
            line.is_skipping = false;
            line.is_asked = false;
        });
    }

    /// Signs a person in with a password they made for this app. Any other
    /// password is refused, and so is a connection that is not encrypted.
    pub fn sign_in(&mut self, name: &str, password: &str) -> Waiting<'_, SignedIn> {
        let (name, password) = (name.to_owned(), password.to_owned());
        Waiting::new(async move {
            hall::with(self.number, |line| line.entry = None);
            host::part_sign_in(self.number, &name, &password);
            let entry = self.until(|line| line.entry.take()).await?;
            let id = entry.ok_or_else(Error::denied)?;
            Ok(SignedIn {
                connection: self.number,
                id,
            })
        })
    }

    /// Says that you know who this is, for devices with a key of their own. A
    /// connection that neither signs in nor is identified ends after 5 minutes.
    pub fn identified(&mut self) -> Result<()> {
        host::part_identified(self.number);
        Ok(())
    }

    /// Hears from now on what is told to this name, up to 100 names.
    pub fn listen(&mut self, name: &str) -> Result<()> {
        if host::part_listen(self.number, name) {
            Ok(())
        } else {
            Err(Error::new(
                ErrorKind::Limit,
                "a connection listens to at most 100 names of up to 200 bytes",
            ))
        }
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        host::part_close(self.number);
        if self.is_outward {
            hall::leave(self.number);
        }
    }
}
