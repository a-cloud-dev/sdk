//! Rules, the absence reply and the signature.

use std::panic::Location;

use serde::{Deserialize, Serialize};

use super::writing;
use crate::error::at;
use crate::{Result, Timestamp, host};

/// Which part of a new message a rule looks at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum RuleField {
    Sender,
    Recipient,
    Subject,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum Action {
    MoveTo(String),
    MarkRead,
    Star,
}

/// What happens to a new message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub field: RuleField,
    pub contains: String,
    pub action: Action,
    pub enabled: bool,
}

/// The reply people get while the person is away.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vacation {
    pub enabled: bool,
    pub subject: String,
    pub text: String,
    pub start: Option<Timestamp>,
    pub end: Option<Timestamp>,
}

#[track_caller]
pub fn rules() -> Result<Vec<Rule>> {
    at(host::mail_rules(), Location::caller())
}

/// Replaces all rules, at most 100.
#[track_caller]
pub fn set_rules(rules: &[Rule]) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::mail_set_rules(rules), location)
}

#[track_caller]
pub fn vacation() -> Result<Vacation> {
    at(host::mail_vacation(), Location::caller())
}

#[track_caller]
pub fn set_vacation(vacation: &Vacation) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::mail_set_vacation(vacation), location)
}

#[track_caller]
pub fn signature() -> Result<String> {
    at(host::mail_signature(), Location::caller())
}

#[track_caller]
pub fn set_signature(signature: &str) -> Result<()> {
    let location = Location::caller();
    writing(location)?;
    at(host::mail_set_signature(signature), location)
}
