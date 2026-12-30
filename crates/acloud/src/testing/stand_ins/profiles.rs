//! Job titles and departments of the people, and who may change them.

use super::StandIns;
use crate::directory::Position;
use crate::host::{Answer, Fault, FaultKind};
use crate::profiles::Changeable;

const LONGEST: usize = 100;

fn denied(message: &str) -> Fault {
    Fault::new(FaultKind::Denied, message)
}

fn line(field: &str, text: &str) -> Answer<String> {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() > LONGEST {
        let message = format!("{field}: use at most 100 characters");
        return Err(Fault::new(FaultKind::Invalid, message));
    }
    Ok(line)
}

impl StandIns {
    /// Gives a person a job title and a department.
    pub fn set_position(&mut self, person: &str, title: &str, department: &str) {
        let account = self.accounts.entry(person.to_owned()).or_default();
        account.position = Position {
            title: title.to_owned(),
            department: department.to_owned(),
        };
    }

    /// Says which of the two single sign-on delivers, so that nobody changes it here.
    pub fn deliver_position(&mut self, person: &str, title: bool, department: bool) {
        let account = self.accounts.entry(person.to_owned()).or_default();
        account.delivered = (title, department);
    }

    /// The job title and the department a person has now.
    pub fn position(&self, person: &str) -> Position {
        let account = self.accounts.get(person);
        account
            .map(|account| account.position.clone())
            .unwrap_or_default()
    }

    pub(super) fn position_shown(&self, person: &str) -> Option<Position> {
        let is_shown =
            self.is_known(person) && (!self.background || self.sharing.is_in_a_given_group(person));
        is_shown.then(|| self.position(person))
    }

    fn require_administrator(&self) -> Answer<()> {
        if self.background {
            return Err(denied("only a person changes profiles, not a job or event"));
        }
        if self.is_called {
            return Err(denied(
                "another plugin does not change profiles through yours",
            ));
        }
        let mine = self.accounts.get(&self.acting);
        if mine.is_some_and(|mine| mine.is_administrator) {
            return Ok(());
        }
        Err(denied(
            "only an administrator changes profiles: stand_ins().make_administrator",
        ))
    }

    pub(super) fn changeable(&self, person: &str) -> Answer<Option<Changeable>> {
        self.require_administrator()?;
        let account = self.accounts.get(person);
        let (title, department) = account.map(|account| account.delivered).unwrap_or_default();
        Ok(self.is_known(person).then_some(Changeable {
            title: !title,
            department: !department,
        }))
    }

    pub(super) fn change_position(
        &mut self,
        person: &str,
        title: Option<&str>,
        department: Option<&str>,
    ) -> Answer<()> {
        self.require_administrator()?;
        if !self.is_by_hand {
            let message =
                "a profile changes only in a `post`, `put`, `patch` or `delete` of a page";
            return Err(denied(message));
        }
        if self.open {
            let message = "not inside a transaction";
            return Err(Fault::new(FaultKind::Invalid, message));
        }
        let title = title.map(|text| line("title", text)).transpose()?;
        let department = department
            .map(|text| line("department", text))
            .transpose()?;
        let free = self
            .changeable(person)?
            .ok_or_else(|| Fault::new(FaultKind::NotFound, ""))?;
        let now = self.position(person);
        let next = Position {
            title: title.unwrap_or_else(|| now.title.clone()),
            department: department.unwrap_or_else(|| now.department.clone()),
        };
        let is_refused = [
            ("title", free.title, next.title != now.title),
            (
                "department",
                free.department,
                next.department != now.department,
            ),
        ];
        if let Some((field, ..)) = is_refused.iter().find(|(_, free, new)| *new && !free) {
            let message = format!("{field}: delivered by single sign-on");
            return Err(Fault::new(FaultKind::Invalid, message));
        }
        self.set_position(person, &next.title, &next.department);
        Ok(())
    }
}
