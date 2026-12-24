//! Looks up names on the internet. `plugin.toml` needs `[lookups]`.
//!
//! `Ok(None)` is final: there is no such record. An error of the kind
//! [`Unavailable`](crate::ErrorKind::Unavailable) or
//! [`Limit`](crate::ErrorKind::Limit) says nothing about the record: try again
//! later.

use std::future::poll_fn;
use std::net::IpAddr;
use std::ops::Deref;
use std::time::Duration;

use super::hall;
use super::outward::Failure;
use super::waiting::Waiting;
use crate::{Error, Result, host};

#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum LookupKind {
    Addresses,
    Mx,
    Txt,
    Ptr,
    Tlsa,
}

#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RawRecords {
    Names(Vec<String>),
    Exchanges(Vec<Exchange>),
    NoExchange,
    Keys(Vec<Tlsa>),
}

#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Finding {
    pub records: RawRecords,
    pub ttl: u32,
    pub is_authentic: bool,
}

/// What was found, at least one, and for how long it holds. Use it like a slice.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Records<T> {
    all: Vec<T>,
    /// How long this may be kept.
    pub ttl: Duration,
    /// Whether the owner of the name signed this and the signature was checked.
    /// Always `false` for now, because signatures are not checked yet.
    pub is_authentic: bool,
}

impl<T> Deref for Records<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.all
    }
}

impl<T> IntoIterator for Records<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.all.into_iter()
    }
}

/// A server that takes letters for a domain.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Exchange {
    /// Lower comes first.
    pub preference: u16,
    pub name: String,
}

/// What a domain says about letters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mx {
    /// Try these in this order. Servers with the same preference come in a new
    /// order each time.
    Servers(Records<Exchange>),
    /// The domain takes no letters at all.
    TakesNone,
}

/// A key a server is known by, from a TLSA record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tlsa {
    pub usage: u8,
    pub selector: u8,
    pub matching: u8,
    pub data: Vec<u8>,
}

struct Begun(u64);

impl Drop for Begun {
    fn drop(&mut self) {
        hall::forget_lookup(self.0);
    }
}

async fn ask(kind: LookupKind, name: &str) -> Result<Option<Finding>> {
    let begun = Begun(host::part_look_up(kind, name));
    hall::begin_lookup(begun.0);
    let answer = poll_fn(|context| hall::poll_lookup(begun.0, context.waker())).await;
    Ok(answer?)
}

fn unfitting() -> Error {
    Failure::Unavailable("the answer does not fit the question".to_owned()).into()
}

fn records<T>(all: Vec<T>, found: (u32, bool)) -> Records<T> {
    Records {
        all,
        ttl: Duration::from_secs(u64::from(found.0)),
        is_authentic: found.1,
    }
}

async fn names(kind: LookupKind, name: String) -> Result<Option<Records<String>>> {
    let Some(found) = ask(kind, &name).await? else {
        return Ok(None);
    };
    match found.records {
        RawRecords::Names(all) => Ok(Some(records(all, (found.ttl, found.is_authentic)))),
        _ => Err(unfitting()),
    }
}

/// The servers that take letters for a domain. Without any, the domain itself may
/// still have [`addresses`]: whether you try those is your rule.
pub fn mx(domain: &str) -> Waiting<'static, Option<Mx>> {
    let domain = domain.to_owned();
    Waiting::new(async move {
        let Some(found) = ask(LookupKind::Mx, &domain).await? else {
            return Ok(None);
        };
        match found.records {
            RawRecords::Exchanges(all) => {
                let servers = records(all, (found.ttl, found.is_authentic));
                Ok(Some(Mx::Servers(servers)))
            }
            RawRecords::NoExchange => Ok(Some(Mx::TakesNone)),
            _ => Err(unfitting()),
        }
    })
}

/// The texts under a name, each in one piece.
pub fn txt(name: &str) -> Waiting<'static, Option<Records<String>>> {
    Waiting::new(names(LookupKind::Txt, name.to_owned()))
}

/// The names an address claims to have. Whoever owns the address chose them: look
/// up their [`addresses`] before you believe one.
pub fn ptr(address: IpAddr) -> Waiting<'static, Option<Records<String>>> {
    Waiting::new(names(LookupKind::Ptr, address.to_string()))
}

/// The addresses of a name. Those of a private network are left out.
pub fn addresses(name: &str) -> Waiting<'static, Option<Records<IpAddr>>> {
    let name = name.to_owned();
    Waiting::new(async move {
        let Some(found) = names(LookupKind::Addresses, name).await? else {
            return Ok(None);
        };
        let all = found
            .all
            .iter()
            .map(|text| text.parse().map_err(|_| unfitting()));
        let all: Vec<IpAddr> = all.collect::<Result<_>>()?;
        Ok(Some(Records {
            all,
            ttl: found.ttl,
            is_authentic: found.is_authentic,
        }))
    })
}

/// The keys of a server, for example under `_25._tcp.mx.example.org`.
pub fn tlsa(name: &str) -> Waiting<'static, Option<Records<Tlsa>>> {
    let name = name.to_owned();
    Waiting::new(async move {
        let Some(found) = ask(LookupKind::Tlsa, &name).await? else {
            return Ok(None);
        };
        match found.records {
            RawRecords::Keys(all) => Ok(Some(records(all, (found.ttl, found.is_authentic)))),
            _ => Err(unfitting()),
        }
    })
}
