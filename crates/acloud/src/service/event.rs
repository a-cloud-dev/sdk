//! What the server tells the running part.

use super::dns::Finding;
use super::outward::Failure;

/// Something that happened on a connection, named by its number.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub enum PartEvent {
    Arrived {
        connection: u64,
        port: String,
        peer: String,
    },
    Received {
        connection: u64,
        bytes: Vec<u8>,
    },
    Sent(u64),
    Secured(u64),
    Closed {
        connection: u64,
        /// The server cut it off because the other side sent the key back.
        has_repeated_key: bool,
    },
    Told {
        connection: u64,
        text: String,
    },
    Missed(u64),
    Answered {
        step: u64,
        answer: Result<Vec<u8>, String>,
    },
    SignedIn {
        connection: u64,
        person: Option<String>,
    },
    Stopping(u64),
    Opened {
        connection: u64,
        peer: Result<String, Failure>,
    },
    Found {
        lookup: u64,
        answer: Result<Option<Finding>, Failure>,
    },
}
