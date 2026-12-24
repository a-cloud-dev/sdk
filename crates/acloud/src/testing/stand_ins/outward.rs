//! Other servers and their names, without a network.

use std::collections::{BTreeMap, VecDeque};

use crate::service::dns::{Exchange, Finding, LookupKind, RawRecords, Tlsa};
use crate::service::{Failure, PartEvent, Trust};

use super::connections::{Network, next_number};

const TTL: u32 = 300;

/// What other servers have to offer when a connection to them is encrypted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Certificate {
    /// One for the right name.
    #[default]
    Valid,
    /// One that nobody vouches for.
    Unknown,
    /// None at all: every encryption fails.
    Missing,
}

impl Certificate {
    pub(super) fn is_taken(self, trust: Trust) -> bool {
        match self {
            Self::Valid => true,
            Self::Unknown => trust == Trust::Any,
            Self::Missing => false,
        }
    }
}

#[derive(Default)]
pub(super) struct Far {
    certificate: Certificate,
    visitors: VecDeque<u64>,
}

/// What names on the internet lead to, under `stand_ins().names`. A name that
/// nothing was set for has no records.
#[derive(Default)]
pub struct TestNames {
    records: BTreeMap<(LookupKind, String), RawRecords>,
    broken: Vec<String>,
    pub(super) servers: BTreeMap<(String, u16), Far>,
}

fn lowered(name: &str) -> String {
    name.trim_end_matches('.').to_ascii_lowercase()
}

impl TestNames {
    fn set(&mut self, kind: LookupKind, name: &str, records: RawRecords) {
        self.records.insert((kind, lowered(name)), records);
    }

    fn set_names(&mut self, kind: LookupKind, name: &str, found: &[&str]) {
        let found = found.iter().map(|one| (*one).to_owned()).collect();
        self.set(kind, name, RawRecords::Names(found));
    }

    /// The servers that take mail for a domain, with their preference.
    pub fn mx(&mut self, domain: &str, servers: &[(u16, &str)]) {
        let mut found: Vec<Exchange> = servers
            .iter()
            .map(|(preference, name)| Exchange {
                preference: *preference,
                name: lowered(name),
            })
            .collect();
        found.sort_by_key(|one| one.preference);
        self.set(LookupKind::Mx, domain, RawRecords::Exchanges(found));
    }

    /// A domain that says it takes no mail at all.
    pub fn takes_no_mail(&mut self, domain: &str) {
        self.set(LookupKind::Mx, domain, RawRecords::NoExchange);
    }

    pub fn txt(&mut self, name: &str, texts: &[&str]) {
        self.set_names(LookupKind::Txt, name, texts);
    }

    pub fn ptr(&mut self, address: &str, names: &[&str]) {
        self.set_names(LookupKind::Ptr, address, names);
    }

    pub fn addresses(&mut self, name: &str, addresses: &[&str]) {
        self.set_names(LookupKind::Addresses, name, addresses);
    }

    pub fn tlsa(&mut self, name: &str, keys: &[Tlsa]) {
        self.set(LookupKind::Tlsa, name, RawRecords::Keys(keys.to_vec()));
    }

    /// Looking this name up fails from now on, or works again.
    pub fn set_broken(&mut self, name: &str, is_broken: bool) {
        self.broken.retain(|known| *known != lowered(name));
        if is_broken {
            self.broken.push(lowered(name));
        }
    }

    pub(super) fn look_up(&self, kind: LookupKind, name: &str) -> Result<Option<Finding>, Failure> {
        let name = lowered(name);
        if self.broken.contains(&name) {
            return Err(Failure::Unavailable("no name server answers".to_owned()));
        }
        let found = self.records.get(&(kind, name));
        Ok(found.map(|records| Finding {
            records: records.clone(),
            ttl: TTL,
            is_authentic: false,
        }))
    }

    pub(in crate::testing) fn open(&mut self, name: &str, port: u16, certificate: Certificate) {
        let far = self.servers.entry((lowered(name), port)).or_default();
        far.certificate = certificate;
    }

    pub(in crate::testing) fn shut(&mut self, name: &str, port: u16) {
        self.servers.remove(&(lowered(name), port));
    }

    pub(in crate::testing) fn visitor(&mut self, name: &str, port: u16) -> Option<u64> {
        let far = self.servers.get_mut(&(lowered(name), port))?;
        far.visitors.pop_front()
    }

    /// Lets the plugin into a server and says what that server is known by.
    pub(super) fn enter(
        &mut self,
        name: &str,
        port: u16,
        trust: Option<Trust>,
    ) -> Result<(u64, Certificate), Failure> {
        let reason = |text: &str| Failure::Unavailable(text.to_owned());
        let far = self.servers.get_mut(&(lowered(name), port));
        let far = far.ok_or_else(|| reason("nothing answers there"))?;
        if trust.is_some_and(|trust| !far.certificate.is_taken(trust)) {
            return Err(reason("the certificate was not taken"));
        }
        let number = next_number();
        far.visitors.push_back(number);
        Ok((number, far.certificate))
    }
}

impl Network {
    pub(super) fn answer_connect(
        &mut self,
        entered: Result<(u64, Certificate), Failure>,
        is_secure: bool,
    ) -> u64 {
        let (connection, peer) = match entered {
            Ok((number, certificate)) => {
                self.lay(number, is_secure, Some(certificate));
                (number, Ok("192.0.2.25".to_owned()))
            }
            Err(failure) => (next_number(), Err(failure)),
        };
        self.push(PartEvent::Opened { connection, peer });
        connection
    }
}
