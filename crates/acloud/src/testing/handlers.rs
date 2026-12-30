//! Runs the handlers of the plugin the way the server calls them.

use std::cell::RefMut;
use std::fmt::Display;

use serde::Serialize;

use super::TestApp;
use crate::__private::{SearchHandler, ServeHandler};
use crate::__private::{ShellHandler, ToolHandler};
use crate::events::{Delivery, Event, platform};
use crate::http::Method;
use crate::http::Response;
use crate::pages::{Answer, FileSource, Visit};
use crate::search::Batch;
use crate::serve::Served;
use crate::shell::AgendaEntry;
use crate::tools::{self, Outcome};
use crate::{
    __private::EventHandler, __private::JobHandler, __private::PageHandler,
    __private::WebhookHandler,
};
use crate::{Error, Result, Subject, Timestamp};

use super::stand_ins::{Asker, QueuedJob, StandIns};

const AGENDA: u32 = 100;

fn told(outcome: std::result::Result<(), String>) -> Result<()> {
    outcome.map_err(Error::internal)
}

/// The server takes no more files with one request.
const MAX_FILES_PER_VISIT: usize = 20;

impl TestApp {
    /// What the services were asked to do, to check and to prepare.
    pub fn stand_ins(&mut self) -> RefMut<'_, StandIns> {
        self.stand_ins.borrow_mut()
    }

    /// Runs the queued jobs that are due, and those they queue. Returns how many
    /// ran. A failed job stays queued.
    pub fn run_jobs(&mut self) -> Result<usize> {
        let mut ran = 0;
        loop {
            let now = Timestamp::now();
            let due = |job: &QueuedJob| job.run_at.is_none_or(|at| at <= now);
            let mut held = self.stand_ins.borrow_mut();
            let Some(at) = held.jobs.iter().position(due) else {
                return Ok(ran);
            };
            let job = held.jobs.remove(at);
            drop(held);
            if job.by_assistant {
                self.stand_ins.borrow_mut().asker = Asker::Assistant;
            }
            let outcome = self.run_job(&job.name, &job.input);
            self.stand_ins.borrow_mut().asker = Asker::Usual;
            if let Err(error) = outcome {
                self.stand_ins.borrow_mut().jobs.push(job);
                return Err(error);
            }
            ran += 1;
        }
    }

    /// Runs one job, such as a scheduled one with the input `""`.
    pub fn run_job(&mut self, name: &str, input: &str) -> Result<()> {
        let _installed = self.installed();
        self.stand_ins.borrow_mut().background = true;
        let mut handlers = inventory::iter::<JobHandler>.into_iter();
        let outcome = handlers.find_map(|handler| (handler.0)(name, input, 1));
        let outcome = outcome.ok_or_else(|| Error::internal("there is no job of this name"))?;
        self.over_limit().map_or_else(|| told(outcome), Err)
    }

    /// Hands `body` to the webhook `name`, as the server does once the
    /// signature has been checked.
    pub fn report(&mut self, name: &str, about: impl Display, body: &[u8]) -> Result<()> {
        let _installed = self.installed();
        let mut held = self.stand_ins.borrow_mut();
        (held.background, held.asker) = (true, Asker::Webhook);
        drop(held);
        let about = about.to_string();
        let mut handlers = inventory::iter::<WebhookHandler>.into_iter();
        let outcome = handlers.find_map(|handler| (handler.0)(name, &about, body));
        self.stand_ins.borrow_mut().asker = Asker::Usual;
        let outcome = outcome.ok_or_else(|| Error::internal("there is no webhook of this name"))?;
        self.over_limit().map_or_else(|| told(outcome), Err)
    }

    /// Calls a tool as the signed-in person, the way an assistant does.
    pub fn tool(&mut self, name: &str, input: &impl Serialize) -> Result<Outcome> {
        let input = serde_json::to_string(input).map_err(Error::internal)?;
        let _installed = self.installed();
        let mut held = self.stand_ins.borrow_mut();
        (held.background, held.asker) = (false, Asker::Assistant);
        drop(held);
        let mut handlers = inventory::iter::<ToolHandler>.into_iter();
        let outcome = handlers.find_map(|handler| (handler.0)(name, &input));
        self.stand_ins.borrow_mut().asker = Asker::Usual;
        let outcome = outcome.unwrap_or_else(|| Err(tools::unknown()));
        self.over_limit().map_or(outcome, Err)
    }

    /// Hands an event to the handler that asked for it, as if its plugin had
    /// published it about the thing with this id.
    pub fn deliver<T>(&mut self, event: Event<T>, about: impl Display) -> Result<()> {
        let subject = Subject::new(event.kind(), about);
        self.hand_over(event.source(), event.name(), subject)
    }

    /// Delivers what happened to given files since the last call: what people
    /// did with `stand_ins` and what the plugin wrote itself. Returns how many
    /// events there were.
    pub fn deliver_file_events(&mut self) -> Result<usize> {
        let told = self.stand_ins.borrow_mut().take_told();
        let count = told.len();
        for (name, kind, id) in told {
            self.hand_over("platform", name, Subject::new(kind, id))?;
        }
        Ok(count)
    }

    /// An administrator gives a thing the plugin left to them to this person, and the
    /// plugin hears of it.
    pub fn hand_over_left(&mut self, kind: &str, id: impl Display, to: &str) -> Result<()> {
        self.decide(
            &platform::THING_HANDED_OVER,
            (kind, id.to_string()),
            Some(to),
        )
    }

    /// An administrator has a thing deleted that the plugin left to them, and the plugin
    /// hears of it.
    pub fn delete_left(&mut self, kind: &str, id: impl Display) -> Result<()> {
        self.decide(&platform::THING_DELETED, (kind, id.to_string()), None)
    }

    /// The plugin hears again what an administrator decided, as it does until its handler
    /// has returned `Ok`.
    pub fn repeat_decision(&mut self, kind: &str, id: impl Display) -> Result<()> {
        let key = (kind.to_owned(), id.to_string());
        let decision = self.stand_ins.borrow().decision(&key);
        let name = match decision {
            Some(true) => platform::THING_HANDED_OVER.name(),
            Some(false) => platform::THING_DELETED.name(),
            None => return Err(Error::internal("no decision waits for an answer")),
        };
        self.hand_over("platform", name, Subject::new(kind, key.1))
    }

    fn decide<T>(
        &mut self,
        event: &Event<T>,
        (kind, id): (&str, String),
        to: Option<&str>,
    ) -> Result<()> {
        let key = (kind.to_owned(), id);
        let decided = self.stand_ins.borrow_mut().decide(&key, to);
        decided.map_err(Error::internal)?;
        self.hand_over(event.source(), event.name(), Subject::new(kind, key.1))
    }

    fn hand_over(&mut self, source: &str, name: &str, subject: Subject) -> Result<()> {
        let delivery = Delivery {
            id: "1".to_owned(),
            source: source.to_owned(),
            name: name.to_owned(),
            subject,
            at: Timestamp::now(),
        };
        let _installed = self.installed();
        let is_farewell = source == "platform" && name == "person.removed";
        let gone = is_farewell.then(|| delivery.subject.id.clone());
        let decided = platform::is_decision(&delivery)
            .then(|| (delivery.subject.kind.clone(), delivery.subject.id.clone()));
        let mut held = self.stand_ins.borrow_mut();
        (held.background, held.farewells.told) = (true, gone);
        held.farewells.decided = decided;
        drop(held);
        let mut handlers = inventory::iter::<EventHandler>.into_iter();
        let outcome = handlers.find_map(|handler| (handler.0)(&delivery));
        let mut held = self.stand_ins.borrow_mut();
        (held.farewells.told, held.farewells.decided) = (None, None);
        drop(held);
        let outcome = outcome.ok_or_else(|| Error::internal("no handler hears this event"))?;
        self.over_limit().map_or_else(|| told(outcome), Err)
    }

    /// Visits a page the way the browser does.
    pub fn visit(&mut self, method: Method, address: &str, input: &impl Serialize) -> Answer {
        self.asked(method, address, input, &[])
    }

    /// Loads some properties of a page again, as a visit with `only` does.
    pub fn visit_only(&mut self, address: &str, only: &[&str]) -> Answer {
        self.asked(Method::Get, address, &(), only)
    }

    fn asked(
        &mut self,
        method: Method,
        address: &str,
        input: &impl Serialize,
        only: &[&str],
    ) -> Answer {
        let (path, query) = address.split_once('?').unwrap_or((address, ""));
        let (files, visitor) = {
            let mut held = self.stand_ins.borrow_mut();
            let sends = method != Method::Get;
            let files = if sends {
                std::mem::take(&mut held.attached)
            } else {
                Vec::new()
            };
            (files, held.visitor.clone())
        };
        if files.len() > MAX_FILES_PER_VISIT {
            return Answer::Invalid(vec![(
                "files".to_owned(),
                "name up to 20 different files".to_owned(),
            )]);
        }
        let _installed = self.installed();
        self.stand_ins.borrow_mut().hand_blobs(&files);
        self.stand_ins.borrow_mut().is_by_hand = method != Method::Get;
        let visit = || {
            Some(Visit {
                method,
                path: path.to_owned(),
                query: query.to_owned(),
                input: serde_json::to_string(input).ok()?,
                files,
                only: only.iter().map(|name| (*name).to_owned()).collect(),
                visitor,
            })
        };
        let handler = inventory::iter::<PageHandler>.into_iter().next();
        match (handler, visit()) {
            (Some(handler), Some(visit)) => {
                let answer = (handler.0)(visit);
                self.require_kept(&answer);
                self.over_limit().map_or(answer, |_| Answer::Failed)
            }
            _ => Answer::NotFound,
        }
    }

    /// The browser asks for a shown blob in a request of its own, which finds
    /// kept ones only.
    fn require_kept(&self, answer: &Answer) {
        let Answer::Page(screen) = answer else {
            return;
        };
        let held = self.stand_ins.borrow();
        for file in &screen.files {
            if let FileSource::Blob(id) = &file.source {
                assert!(
                    held.blob(id).is_some_and(|(_, is_kept)| is_kept),
                    "the page shows the blob {id}, which is not kept, so the browser gets 404: \
                     call blobs::keep on it before showing it, or show a Drive file with drive_file"
                );
            }
        }
    }

    /// The number the plugin shows at its entry in the navigation.
    pub fn badge(&mut self) -> Result<u32> {
        let _installed = self.installed();
        let handler = inventory::iter::<ShellHandler>.into_iter().next();
        let handler = handler.ok_or_else(|| Error::internal("no module is marked shell"))?;
        (handler.badge)().map_err(Error::internal)
    }

    /// What the plugin lists on the home page between two times.
    pub fn agenda(&mut self, start: Timestamp, end: Timestamp) -> Result<Vec<AgendaEntry>> {
        let _installed = self.installed();
        let handler = inventory::iter::<ShellHandler>.into_iter().next();
        let handler = handler.ok_or_else(|| Error::internal("no module is marked shell"))?;
        (handler.agenda)(start, end, AGENDA).map_err(Error::internal)
    }

    /// Sends a program's request to the function marked `serve`.
    pub fn served(&mut self, request: Served) -> Result<Response> {
        let _installed = self.installed();
        let handler = inventory::iter::<ServeHandler>.into_iter().next();
        let handler = handler.ok_or_else(|| Error::internal("no function is marked serve"))?;
        Ok((handler.0)(request))
    }

    /// Asks the plugin for its search entries, as after a lost index.
    pub fn search_entries(&mut self, after: Option<String>, limit: u32) -> Result<Batch> {
        let _installed = self.installed();
        let handler = inventory::iter::<SearchHandler>.into_iter().next();
        let handler = handler.ok_or_else(|| Error::internal("no function is a search_source"))?;
        (handler.0)(after, limit).map_err(Error::internal)
    }
}
