//! Paths of the server itself that the plugin answers, for programs.
//!
//! The manifest declares them with `[[serves]]`, an administrator approves each,
//! and programs sign in with an app password. Mark one function with
//! [`serve`](macro@crate::serve); it gets every request below those paths, with
//! any method.

use crate::http::{Response, refusal};
use crate::{Result, blobs::Blob, db};

/// A request of a program.
#[derive(Clone, Debug)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Served {
    /// As sent, in capitals: `GET`, `PROPFIND`, `MKCALENDAR`.
    pub method: String,
    /// The whole path, decoded, without `..` and empty parts.
    pub path: String,
    pub query: String,
    /// Never credentials or cookies.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    /// A body too large for `body`, which is then empty.
    pub upload: Option<Blob>,
}

impl Served {
    #[doc(hidden)]
    pub fn handed(
        method: String,
        path: String,
        query: String,
        headers: Vec<(String, String)>,
        (body, upload): (Vec<u8>, Option<Blob>),
    ) -> Self {
        Self {
            method,
            path,
            query,
            headers,
            body,
            upload,
        }
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// The parts of the path after `claim`, or `None` if it is not below it.
    pub fn below(&self, claim: &str) -> Option<Vec<&str>> {
        let rest = self.path.strip_prefix(claim)?;
        if !rest.is_empty() && !rest.starts_with('/') {
            return None;
        }
        Some(rest.split('/').filter(|part| !part.is_empty()).collect())
    }
}

#[doc(hidden)]
pub fn handle(request: Served, function: fn(Served) -> Result<Response>) -> Response {
    db::run(false, || function(request)).unwrap_or_else(refusal)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(path: &str) -> Served {
        Served {
            method: "PROPFIND".to_owned(),
            path: path.to_owned(),
            query: String::new(),
            headers: Vec::new(),
            body: Vec::new(),
            upload: None,
        }
    }

    #[test]
    fn a_path_is_below_a_claim_only_at_a_whole_part() {
        assert_eq!(at("/notes/a/b/").below("/notes"), Some(vec!["a", "b"]));
        assert_eq!(at("/notes").below("/notes"), Some(Vec::new()));
        assert_eq!(at("/notesx").below("/notes"), None);
    }
}
