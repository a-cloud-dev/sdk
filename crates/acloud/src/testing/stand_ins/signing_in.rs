//! When a key may leave over a connection, as the server decides it.

use base64::{Engine, engine::general_purpose::STANDARD};

use super::StandIns;
use crate::service::{SignIn, is_user};

const LONGEST_COMMAND: usize = 510;
const MOST_MISSES: u8 = 3;
const WATCHED_FOR_A_WORD: usize = 1024;
const SHORTEST_ANYWHERE: usize = 8;
const SHORTEST_WORD: usize = 4;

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

#[derive(Clone, Copy)]
enum Protocol {
    Smtp,
    Imap,
}

#[derive(Clone, Copy)]
enum Command {
    Greeting,
    Encryption,
    Key(Wanted),
}

#[derive(Clone, Copy, Default)]
enum Stage {
    #[default]
    Arriving,
    Free(Protocol),
    Waiting(Protocol, Command),
    Encrypting(Protocol),
    Ready(Protocol, Wanted),
    Over,
}

enum Reply {
    /// More of the same answer follows.
    Part,
    /// Said by an IMAP server at any time, answers nothing.
    Aside,
    Question,
    Granted,
    Refused,
    Strange,
}

/// Follows what is said on a connection the plugin opened. A key leaves only
/// where the server waits for nothing else: one command at a time, each with its
/// whole answer read, and only greetings before the sign-in.
#[derive(Default)]
pub(super) struct Talk {
    pub(super) is_verified: bool,
    /// Where the plugin connected to, as a key for it is kept.
    pub(super) address: String,
    stage: Stage,
    tag: String,
    said: String,
    heard: String,
    misses: u8,
    /// The line that signed in and the key in it.
    sent: Vec<String>,
    seen: String,
}

/// Whether a server sent this back. Few letters count only as a word of their own
/// near the beginning, or every other answer would seem to repeat them.
fn is_repeated(form: &str, seen: &str) -> bool {
    let is_of_a_word = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    if form.len() >= SHORTEST_ANYWHERE {
        return seen.contains(form);
    }
    form.len() >= SHORTEST_WORD
        && seen.match_indices(form).any(|(start, _)| {
            let is_open = !seen[..start].ends_with(is_of_a_word);
            let next = seen[start + form.len()..].chars().next();
            start < WATCHED_FOR_A_WORD && is_open && next.is_some_and(|next| !is_of_a_word(next))
        })
}

fn next_line(held: &mut String) -> Option<String> {
    let end = held.find('\n')?;
    let line: String = held.drain(..=end).collect();
    Some(line.strip_suffix("\r\n").unwrap_or(&line).to_owned())
}

fn is_clean(line: &str) -> bool {
    !line.chars().any(char::is_control)
}

fn is_encoded_user(line: &str) -> bool {
    let user = STANDARD.decode(line).ok();
    let user = user.and_then(|user| String::from_utf8(user).ok());
    user.is_some_and(|user| is_user(&user))
}

fn mechanism(name: &str) -> Option<Command> {
    match name {
        "PLAIN" => Some(Command::Key(Wanted::Plain)),
        "LOGIN" => Some(Command::Key(Wanted::User)),
        _ => None,
    }
}

fn command(protocol: Protocol, words: &[&str]) -> Option<Command> {
    match (protocol, words) {
        (Protocol::Smtp, ["NOOP"] | ["EHLO" | "HELO" | "LHLO", _])
        | (Protocol::Imap, ["NOOP" | "CAPABILITY"] | ["ID", ..]) => Some(Command::Greeting),
        (_, ["STARTTLS"]) => Some(Command::Encryption),
        (Protocol::Smtp, ["AUTH", name]) | (Protocol::Imap, ["AUTHENTICATE", name]) => {
            mechanism(name)
        }
        _ => None,
    }
}

fn reply_of_smtp(line: &str) -> Reply {
    let (code, rest) = line.split_at_checked(3).unwrap_or((line, ""));
    let is_code = code.len() == 3 && code.bytes().all(|byte| byte.is_ascii_digit());
    if !is_code || code == "421" || !(rest.is_empty() || rest.starts_with(['-', ' '])) {
        return Reply::Strange;
    }
    match code.as_bytes()[0] {
        _ if rest.starts_with('-') => Reply::Part,
        _ if code == "334" => Reply::Question,
        b'2' => Reply::Granted,
        b'4' | b'5' => Reply::Refused,
        _ => Reply::Strange,
    }
}

fn reply_of_imap(line: &str, tag: &str) -> Reply {
    let mut words = line.splitn(3, ' ');
    match (words.next(), words.next()) {
        _ if line.ends_with('}') => Reply::Strange,
        (Some("*"), Some("BYE")) => Reply::Strange,
        (Some("*"), Some(_)) => Reply::Aside,
        (Some("+"), _) => Reply::Question,
        (Some(first), Some("OK")) if first == tag => Reply::Granted,
        (Some(first), Some("NO" | "BAD")) if first == tag => Reply::Refused,
        _ => Reply::Strange,
    }
}

impl Talk {
    pub(super) fn said(&mut self, bytes: &[u8]) {
        self.said.push_str(&String::from_utf8_lossy(bytes));
        while let Some(line) = next_line(&mut self.said) {
            let is_simple = is_clean(&line) && line.is_ascii() && line.len() <= LONGEST_COMMAND;
            self.stage = match self.stage {
                Stage::Free(protocol) if is_simple => self.asked(protocol, &line),
                Stage::Ready(protocol, Wanted::User) if is_simple && is_encoded_user(&line) => {
                    Stage::Waiting(protocol, Command::Key(Wanted::Login))
                }
                _ => Stage::Over,
            };
        }
    }

    fn asked(&mut self, protocol: Protocol, line: &str) -> Stage {
        let upper = line.to_ascii_uppercase();
        let mut words: Vec<&str> = upper.split(' ').collect();
        if matches!(protocol, Protocol::Imap) {
            let tag = line.split(' ').next().unwrap_or_default();
            if tag.is_empty() || !tag.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
                return Stage::Over;
            }
            tag.clone_into(&mut self.tag);
            words.remove(0);
        }
        match command(protocol, &words) {
            Some(asked) if !line.contains('{') => Stage::Waiting(protocol, asked),
            _ => Stage::Over,
        }
    }

    pub(super) fn repeats_the_key(&mut self, bytes: &[u8]) -> bool {
        if self.sent.is_empty() {
            return false;
        }
        self.seen.push_str(&String::from_utf8_lossy(bytes));
        self.sent.iter().any(|form| is_repeated(form, &self.seen))
    }

    pub(super) fn heard(&mut self, bytes: &[u8]) {
        self.heard.push_str(&String::from_utf8_lossy(bytes));
        while let Some(line) = next_line(&mut self.heard) {
            self.stage = self.answered(&line);
        }
    }

    fn answered(&self, line: &str) -> Stage {
        let protocol = match self.stage {
            _ if !is_clean(line) => return Stage::Over,
            Stage::Arriving if line.starts_with("220-") => return Stage::Arriving,
            Stage::Arriving if line == "220" || line.starts_with("220 ") => {
                return Stage::Free(Protocol::Smtp);
            }
            Stage::Arriving if line.starts_with("* OK") => return Stage::Free(Protocol::Imap),
            Stage::Free(protocol) | Stage::Waiting(protocol, _) | Stage::Ready(protocol, _) => {
                protocol
            }
            Stage::Arriving | Stage::Encrypting(_) | Stage::Over => return Stage::Over,
        };
        let reply = match protocol {
            Protocol::Smtp => reply_of_smtp(line),
            Protocol::Imap => reply_of_imap(line, &self.tag),
        };
        match (self.stage, reply) {
            (stage, Reply::Aside) | (stage @ Stage::Waiting(..), Reply::Part) => stage,
            (Stage::Waiting(_, Command::Greeting), Reply::Granted | Reply::Refused)
            | (Stage::Waiting(_, Command::Encryption), Reply::Refused) => Stage::Free(protocol),
            (Stage::Waiting(_, Command::Encryption), Reply::Granted) => Stage::Encrypting(protocol),
            (Stage::Waiting(_, Command::Key(wanted)), Reply::Question) => {
                Stage::Ready(protocol, wanted)
            }
            _ => Stage::Over,
        }
    }

    pub(super) fn encrypted(&mut self, is_verified: bool) {
        self.is_verified = is_verified;
        self.stage = match self.stage {
            Stage::Arriving if self.is_silent() => Stage::Arriving,
            Stage::Encrypting(protocol) if self.is_silent() => Stage::Free(protocol),
            _ => Stage::Over,
        };
    }

    fn is_silent(&self) -> bool {
        self.said.is_empty() && self.heard.is_empty()
    }

    fn awaits(&self, form: SignIn<'_>) -> bool {
        let is_fitting = match (self.stage, form) {
            (Stage::Ready(_, Wanted::Plain), SignIn::Plain(user)) => is_user(user),
            (Stage::Ready(_, Wanted::Login), SignIn::Login) => true,
            _ => false,
        };
        is_fitting && self.is_verified && self.is_silent()
    }

    fn missed(&mut self) {
        self.misses += 1;
        if self.misses == MOST_MISSES {
            self.stage = Stage::Over;
        }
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
        let Some(key) = key else {
            talk.missed();
            return Err("missing");
        };
        talk.stage = Stage::Over;
        let answer = match form {
            SignIn::Plain(user) => STANDARD.encode(format!("\0{user}\0{key}")),
            SignIn::Login => STANDARD.encode(key),
        };
        let line = format!("{answer}\r\n");
        talk.sent = vec![answer, key.clone()];
        Ok(line)
    }
}
