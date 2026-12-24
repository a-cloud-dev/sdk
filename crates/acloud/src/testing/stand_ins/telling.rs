//! Who can see a subject. Notifications and the search ask here.

use super::StandIns;
use crate::__private::DeclaredResource;
use crate::Subject;
use crate::host::{Answer, Fault, FaultKind};

/// An entry or a notification about a kind nobody can see is a mistake.
pub(super) fn require_seen(about: &[Subject]) -> Answer<()> {
    about.iter().try_for_each(|one| {
        let mut declared = inventory::iter::<DeclaredResource>.into_iter();
        if declared.any(|resource| resource.name == one.kind) {
            return Ok(());
        }
        let message = format!("nobody can see `{}`: declare the resource", one.kind);
        Err(Fault::new(FaultKind::Invalid, message))
    })
}

impl StandIns {
    pub(super) fn sees(&self, person: &str, about: &[Subject]) -> Answer<bool> {
        require_seen(about)?;
        let mut about = about.iter();
        Ok(about.all(|one| self.sharing.has_any(person, &one.kind, &one.id)))
    }

    /// Whether the search shows this person the entry: only who can see
    /// everything it is about finds it.
    pub fn finds(&self, person: &str, entry: &str) -> bool {
        let entry = self.search.get(entry);
        entry.is_some_and(|entry| self.sees(person, &entry.about).unwrap_or(false))
    }
}
