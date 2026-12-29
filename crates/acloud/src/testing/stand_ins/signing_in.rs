//! When a key may leave over a connection, as the server decides it.

use base64::{Engine, engine::general_purpose::STANDARD};

use super::StandIns;
use crate::service::SignIn;

const LONGEST_USER: usize = 320;

/// The parts of `reach@host:port`.
pub(super) fn place(address: &str) -> Option<(String, String, u16)> {
    let (reach, address) = address.split_once('@')?;
    let (host, port) = address.rsplit_once(':')?;
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let last = host.rsplit('.').next().unwrap_or_default();
    let is_name = last.bytes().any(|byte| byte.is_ascii_lowercase()) && !host.contains(['*', '@']);
    let port = port.parse().ok().filter(|_| is_name)?;
    Some((reach.to_owned(), host, port))
}

pub(super) fn address((reach, host, port): (String, String, u16)) -> String {
    format!("{reach}@{host}:{port}")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Wanted {
    Plain,
    User,
    Login,
}

#[derive(Clone, Copy, Default)]
enum Stage {
    #[default]
    Greeting,
    Asked(Wanted),
    Ready(Wanted),
    Over,
}

/// Follows what is said on a connection the plugin opened. A key leaves only as
/// the answer to a sign-in with nothing but greetings before it.
#[derive(Default)]
pub(super) struct Talk {
    pub(super) is_verified: bool,
    /// Where the plugin connected to, as a key for it is kept.
    pub(super) address: String,
    stage: Stage,
    said: String,
    heard: String,
}

fn next_line(held: &mut String) -> Option<String> {
    let end = held.find('\n')?;
    let line: String = held.drain(..=end).collect();
    let line = line.trim_end_matches('\n');
    Some(line.strip_suffix('\r').unwrap_or(line).to_owned())
}

fn after_greeting(line: &str) -> Stage {
    let line = line.to_ascii_uppercase();
    let words: Vec<&str> = line.split(' ').collect();
    let is_tag = |word: &str| word.bytes().all(|byte| byte.is_ascii_alphanumeric());
    let mechanism = match words.as_slice() {
        _ if line.contains('{') || line.chars().any(char::is_control) => return Stage::Over,
        ["NOOP" | "CAPA" | "STARTTLS" | "STLS"] | ["EHLO" | "HELO" | "LHLO", _] => {
            return Stage::Greeting;
        }
        [tag, "NOOP" | "CAPABILITY" | "STARTTLS"] | [tag, "ID", ..] if is_tag(tag) => {
            return Stage::Greeting;
        }
        ["AUTH", name] => *name,
        [tag, "AUTHENTICATE", name] if is_tag(tag) => *name,
        _ => return Stage::Over,
    };
    match mechanism {
        "PLAIN" => Stage::Asked(Wanted::Plain),
        "LOGIN" => Stage::Asked(Wanted::User),
        _ => Stage::Over,
    }
}

fn is_question(line: &str) -> bool {
    ["+", "334"].iter().any(|start| {
        let rest = line.strip_prefix(start);
        rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
    })
}

impl Talk {
    pub(super) fn said(&mut self, bytes: &[u8]) {
        self.said.push_str(&String::from_utf8_lossy(bytes));
        while let Some(line) = next_line(&mut self.said) {
            self.stage = match self.stage {
                Stage::Greeting => after_greeting(&line),
                Stage::Ready(Wanted::User) if STANDARD.decode(&line).is_ok() => {
                    Stage::Asked(Wanted::Login)
                }
                _ => Stage::Over,
            };
        }
    }

    pub(super) fn heard(&mut self, bytes: &[u8]) {
        self.heard.push_str(&String::from_utf8_lossy(bytes));
        while let Some(line) = next_line(&mut self.heard) {
            self.stage = match self.stage {
                Stage::Asked(wanted) if is_question(&line) => Stage::Ready(wanted),
                Stage::Asked(_) | Stage::Ready(_) if !line.starts_with("* ") => Stage::Greeting,
                stage => stage,
            };
        }
    }

    pub(super) fn encrypted(&mut self, is_verified: bool) {
        self.is_verified = is_verified;
        self.heard.clear();
        if !matches!(self.stage, Stage::Greeting) || !self.said.is_empty() {
            self.stage = Stage::Over;
        }
    }

    fn awaits(&self, form: SignIn<'_>) -> bool {
        let is_fitting = match (self.stage, form) {
            (Stage::Ready(Wanted::Plain), SignIn::Plain(user)) => {
                (1..=LONGEST_USER).contains(&user.len()) && !user.chars().any(char::is_control)
            }
            (Stage::Ready(Wanted::Login), SignIn::Login) => true,
            _ => false,
        };
        is_fitting && self.is_verified && self.said.is_empty() && self.heard.is_empty()
    }
}

impl StandIns {
    /// The line that signs in, or the word for why there is none.
    pub(super) fn signed_in(
        &self,
        talk: &mut Talk,
        name: &str,
        form: SignIn<'_>,
    ) -> Result<String, &'static str> {
        if !talk.awaits(form) {
            return Err("invalid");
        }
        let kept = self.secret_servers.get(name);
        let is_for_it = kept.is_some_and(|kept| kept.server == talk.address);
        let key = self.secrets.get(name).filter(|_| is_for_it);
        let key = key.ok_or("missing")?;
        talk.stage = Stage::Over;
        let answer = match form {
            SignIn::Plain(user) => STANDARD.encode(format!("\0{user}\0{key}")),
            SignIn::Login => STANDARD.encode(key),
        };
        Ok(format!("{answer}\r\n"))
    }
}
