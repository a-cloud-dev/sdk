//! Other servers and their keys, as the server admits them.

use std::net::IpAddr;

use super::{Kept, StandIns};
use crate::fetch::{Body, Content, HeaderValue, Reply, Request};
use crate::host::{Fault, FaultKind};
use crate::servers::authority;
use crate::testing::declared::{of_another, undeclared};

type Answer<T> = Result<T, Fault>;

const MAX_NAME: usize = 64;
const MAX_TOKEN_SECONDS: i64 = 6 * 60 * 60;
const MOST_SIGNED: usize = 64 * 1024;
const MIN_SIGNING_KEY: usize = 32;
const MAX_VALUE: usize = 4096;
pub(super) const MAX_SECRETS: usize = 200;
pub(super) const MAX_SECRETS_OF_PERSON: usize = 20;
const MAX_REQUESTS_PER_CALL: u32 = 32;
const MAX_BODY: usize = 32 * 1024 * 1024;
const MAX_INLINE: usize = 256 * 1024;

fn fault<T>(kind: FaultKind, message: &str) -> Answer<T> {
    Err(Fault::new(kind, message))
}

pub(super) fn secret_name(name: &str) -> Answer<()> {
    let allowed =
        |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"_-.:".contains(&byte);
    if !name.is_empty() && name.len() <= MAX_NAME && name.bytes().all(allowed) {
        Ok(())
    } else {
        fault(
            FaultKind::Invalid,
            "a secret is named with a-z 0-9 _ - . : and at most 64 of them",
        )
    }
}

fn bound(url: &str) -> &str {
    let rest = url.strip_prefix("https://").unwrap_or(url);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    authority.strip_suffix(":443").unwrap_or(authority)
}

/// The server calls names over https, on its own port or on one an
/// administrator entered.
fn address(url: &str, entered: &[(String, u16)]) -> Answer<()> {
    let Some(rest) = url.strip_prefix("https://") else {
        return fault(FaultKind::Invalid, "only https");
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.contains('@') {
        return fault(
            FaultKind::Invalid,
            "no user name or password in the address",
        );
    }
    let (name, port) = authority.rsplit_once(':').unwrap_or((authority, "443"));
    let is_entered = entered
        .iter()
        .any(|(host, at)| host == name && at.to_string() == port);
    let is_usual = port == "443" && !name.starts_with('[') && name.parse::<IpAddr>().is_err();
    if !is_usual && !is_entered {
        return fault(
            FaultKind::Denied,
            "only a name of a server, on port 443 or on an entered one",
        );
    }
    Ok(())
}

impl StandIns {
    /// Enters a server under `[servers.<name>]`, as the administrator does.
    pub fn server(&mut self, name: &str, host: &str, port: u16) {
        let entries = self.servers.entry(name.to_owned()).or_default();
        entries.push((host.to_owned(), port));
    }

    pub(super) fn entered(&self) -> Vec<(String, u16)> {
        self.servers.values().flatten().cloned().collect()
    }

    pub(super) fn entered_addresses(&self) -> Vec<String> {
        let entered = self.servers.values().flatten();
        entered.map(|(host, port)| authority(host, *port)).collect()
    }

    /// A token a test can read: the key's name and the claims, not signed.
    pub(super) fn signed(&self, name: &str, claims: &str) -> Answer<String> {
        secret_name(name)?;
        match self.secret_servers.get(name) {
            None => return fault(FaultKind::Denied, "this key is not set"),
            Some(kept) if !kept.server.is_empty() => {
                return fault(FaultKind::Invalid, &undeclared(name));
            }
            Some(_) => {}
        }
        self.token(name, claims)
    }

    /// The key of a.cloud, made when it is first asked for. A test needs only
    /// that it stays the same until it is removed.
    pub(super) fn own_key(&mut self, name: &str) -> String {
        if let Some(public) = self.secrets.get(name) {
            return public.clone();
        }
        self.keys_made += 1;
        let made = format!("public-{name}-{}", self.keys_made);
        self.secrets.insert(name.to_owned(), made.clone());
        self.secret_servers.insert(name.to_owned(), Kept::default());
        made
    }

    /// A signature a test can read: the key and the bytes, not signed.
    pub(super) fn sign_bytes(&self, name: &str, content: &[u8]) -> Answer<Vec<u8>> {
        if content.len() > MOST_SIGNED {
            return fault(FaultKind::Invalid, "64 KiB are signed at most");
        }
        let Some(public) = self.secrets.get(name) else {
            return fault(FaultKind::NotFound, "");
        };
        Ok([format!("stand-in.{public}.").as_bytes(), content].concat())
    }

    fn token(&self, name: &str, claims: &str) -> Answer<String> {
        secret_name(name)?;
        if self
            .secrets
            .get(name)
            .is_none_or(|key| key.len() < MIN_SIGNING_KEY)
        {
            return fault(FaultKind::Invalid, "a signing key has at least 32 bytes");
        }
        let exp = serde_json::from_str::<serde_json::Value>(claims)
            .ok()
            .and_then(|found| found.get("exp")?.as_i64());
        let now = crate::Timestamp::now().unix_seconds();
        match exp {
            Some(exp) if exp > now && exp <= now + MAX_TOKEN_SECONDS => {
                Ok(format!("stand-in.{name}.{claims}"))
            }
            _ => fault(FaultKind::Invalid, "exp is at most six hours ahead"),
        }
    }

    pub(super) fn open_hook(&mut self, name: &str, about: &str) -> (String, String) {
        self.hooks_opened += 1;
        let url = format!(
            "https://cloud.example.test/hooks/plugin/{}",
            self.hooks_opened
        );
        let hook = (url, format!("test-only-{}", self.hooks_opened));
        let key = (name.to_owned(), about.to_owned());
        self.webhooks.insert(key, hook.clone());
        hook
    }

    pub(super) fn set_hook_secret(&mut self, name: &str, about: &str, secret: &str) -> Answer<()> {
        let key = (name.to_owned(), about.to_owned());
        let Some(hook) = self.webhooks.get_mut(&key) else {
            return fault(FaultKind::NotFound, "this webhook is not open");
        };
        secret.clone_into(&mut hook.1);
        Ok(())
    }

    pub(super) fn set_secret(&mut self, name: &str, value: &str, kept: Kept) -> Answer<()> {
        secret_name(name)?;
        if value.is_empty() || value.len() > MAX_VALUE || value.chars().any(char::is_control) {
            return fault(
                FaultKind::Invalid,
                "a secret is one line of at most 4096 bytes",
            );
        }
        let before = self.kept_secrets.as_ref().filter(|_| self.background);
        let before = before.and_then(|(_, servers)| servers.get(name));
        let owner = self.secret_servers.get(name).or(before);
        let owner = owner.map(|one| &one.person);
        if owner.is_some_and(|owner| *owner != kept.person) {
            return Err(of_another());
        }
        let others = self.secret_servers.iter();
        let others = others.filter(|(known, one)| *known != name && one.person == kept.person);
        let (most, message) = match kept.person {
            Some(_) => (MAX_SECRETS_OF_PERSON, "20 secrets of one person at most"),
            None => (MAX_SECRETS, "200 secrets at most"),
        };
        if others.count() >= most {
            return fault(FaultKind::Limit, message);
        }
        self.secrets.insert(name.to_owned(), value.to_owned());
        self.secret_servers.insert(name.to_owned(), kept);
        Ok(())
    }

    fn admit(&mut self, request: &Request) -> Answer<()> {
        if self.open {
            return fault(FaultKind::Invalid, "not inside a transaction");
        }
        address(&request.url, &self.entered())?;
        self.sendable(request)?;
        self.asked += 1;
        if self.asked > MAX_REQUESTS_PER_CALL {
            return fault(FaultKind::Limit, "32 requests in one call at most");
        }
        let server = bound(&request.url);
        let is_entered = self.entered_addresses().iter().any(|one| one == server);
        let kept_for = |name: &String| {
            let kept = self.secret_servers.get(name);
            kept.map(|kept| kept.server.as_str())
        };
        let elsewhere = request.headers.iter().any(|(_, value)| match value {
            HeaderValue::Plain(_) => false,
            HeaderValue::Secret(name) | HeaderValue::Bearer(name) => kept_for(name) != Some(server),
            HeaderValue::Signed(name, _) => match kept_for(name) {
                Some("") => !is_entered,
                kept => kept != Some(server),
            },
        });
        if elsewhere {
            return fault(FaultKind::Denied, "this key is not set for this server");
        }
        for (_, value) in &request.headers {
            if let HeaderValue::Signed(name, claims) = value {
                self.token(name, claims)?;
            }
        }
        Ok(())
    }

    /// The body fits and the headers can be written.
    fn sendable(&self, request: &Request) -> Answer<()> {
        let size = match &request.body {
            Body::Bytes(bytes) => bytes.len(),
            Body::Blob(id) => self.own_blob(id)?.bytes.len(),
            Body::Empty => 0,
        };
        if size > MAX_BODY {
            return fault(FaultKind::Limit, "a request is 32 MiB at most");
        }
        let broken = request.headers.iter().any(|(_, value)| match value {
            HeaderValue::Plain(text) => text.chars().any(|c| c != '\t' && c.is_control()),
            HeaderValue::Secret(_) | HeaderValue::Bearer(_) | HeaderValue::Signed(..) => false,
        });
        if broken {
            return fault(FaultKind::Invalid, "header");
        }
        Ok(())
    }

    pub(super) fn send(&mut self, request: Request) -> Answer<Reply> {
        self.admit(&request)?;
        let found = self.answers.iter().rev();
        let found = found
            .filter(|(url, _)| request.url.starts_with(url.as_str()))
            .map(|(_, response)| response.clone())
            .next();
        self.requests.push(request);
        let Some(mut response) = found else {
            return fault(
                FaultKind::Unavailable,
                "no answer was set up for this address",
            );
        };
        if let Content::Bytes(bytes) = &response.content
            && bytes.len() > MAX_INLINE
        {
            let blob = self.new_blob("download", "application/octet-stream", bytes.clone());
            response.content = Content::Blob(blob);
        }
        Ok(response)
    }
}
