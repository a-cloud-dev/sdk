#![cfg(feature = "testing")]
//! Sharing is decided by the server. Here a stand-in answers for it, and the
//! statements go to a real PostgreSQL through the test database.

use std::cell::RefCell;
use std::rc::Rc;

use acloud::host::{Fault, Host, Level, Rows, SettingValue, install};
use acloud::prelude::*;
use acloud::sharing::{Held, accessible};
use acloud::{Actor, Person, Value};

#[derive(Table)]
pub struct Note {
    id: Id,
    title: String,
}

#[derive(Default)]
struct Seen {
    asked: Vec<String>,
    statements: Vec<(String, Vec<Value>)>,
    shared_with: usize,
}

struct Server {
    held: usize,
    seen: Rc<RefCell<Seen>>,
}

type Answer<T> = std::result::Result<T, Fault>;

impl Host for Server {
    fn query(&mut self, statement: &str, parameters: Vec<Value>) -> Answer<Rows> {
        let call = (statement.to_owned(), parameters);
        self.seen.borrow_mut().statements.push(call);
        Ok(Rows::default())
    }

    fn accessible(
        &mut self,
        kind: &str,
        action: &str,
        after: Option<&str>,
        limit: u32,
    ) -> Answer<(Vec<Held>, Option<String>)> {
        let asked = format!("{kind} {action} after {after:?} up to {limit}");
        self.seen.borrow_mut().asked.push(asked);
        let start: usize = after.and_then(|id| id.parse().ok()).unwrap_or(0);
        let end = self.held.min(start + limit as usize);
        let found = (start + 1..=end).map(|id| Held {
            id: id.to_string(),
            actions: vec![action.to_owned()],
        });
        let next = (end < self.held).then(|| end.to_string());
        Ok((found.collect(), next))
    }

    fn register_shared(
        &mut self,
        _kind: &str,
        _id: &str,
        members: &[(Grantee, &[&str])],
    ) -> Answer<()> {
        self.seen.borrow_mut().shared_with = members.len();
        Ok(())
    }

    fn allowed(
        &mut self,
        _kind: &str,
        _id: &str,
        _action: &str,
        people: &[String],
    ) -> Answer<Vec<String>> {
        let asked = format!("allowed for {}", people.len());
        self.seen.borrow_mut().asked.push(asked);
        Ok(people.to_vec())
    }

    fn begin(&mut self) -> Answer<()> {
        Ok(())
    }
    fn commit(&mut self) -> Answer<()> {
        Ok(())
    }
    fn rollback(&mut self) -> Answer<()> {
        Ok(())
    }
    fn actor(&mut self) -> Answer<Actor> {
        Ok(Actor {
            id: "7".to_owned(),
            account: Some("ada".to_owned()),
            name: "Ada".to_owned(),
            language: None,
            time_zone: None,
            is_service: false,
            is_anonymous: false,
        })
    }
    fn people(&mut self, _: &[String]) -> Answer<Vec<Person>> {
        Ok(Vec::new())
    }
    fn setting(&mut self, _: &str) -> Answer<Option<SettingValue>> {
        Ok(None)
    }
    fn log(&mut self, _: Level, _: &str, _: &[(&str, &str)]) {}
}

fn with_server<T>(held: usize, work: impl FnOnce() -> Result<T>) -> Result<(T, Seen)> {
    let seen = Rc::new(RefCell::new(Seen::default()));
    let server = Server {
        held,
        seen: seen.clone(),
    };
    let installed = install(Box::new(server));
    let value = work()?;
    drop(installed);
    let seen = Rc::try_unwrap(seen).map_err(|_| Error::internal("still in use"))?;
    Ok((value, seen.into_inner()))
}

#[test]
fn a_list_of_what_may_be_seen_is_one_statement() -> Result<()> {
    let (_, seen) = with_server(2500, || {
        Note::query()
            .allowed_to("view")?
            .filter(Note::TITLE.eq("a"))
            .order_by("title")
            .all()
    })?;

    assert_eq!(seen.asked.len(), 3, "{:?}", seen.asked);
    assert_eq!(seen.asked[0], "note view after None up to 1000");
    let [(statement, parameters)] = seen.statements.as_slice() else {
        panic!("one statement, not {}", seen.statements.len());
    };
    assert_eq!(
        statement,
        "SELECT \"id\", \"title\" FROM \"note\" WHERE \"id\" IN \
         (SELECT jsonb_array_elements_text($1)::bigint) AND \"title\" = $2 \
         ORDER BY \"title\" ASC"
    );
    let Value::Json(keys) = &parameters[0] else {
        panic!("{parameters:?}");
    };
    assert_eq!(keys.split(',').count(), 2500);
    Ok(())
}

#[test]
fn nothing_held_means_no_rows() -> Result<()> {
    let (_, seen) = with_server(0, || Note::query().allowed_to("view")?.all())?;

    assert!(
        seen.statements[0].0.ends_with("WHERE false"),
        "{:?}",
        seen.statements
    );
    Ok(())
}

#[test]
fn members_and_questions_about_people_reach_the_server() -> Result<()> {
    let people: Vec<String> = (0..250).map(|at| at.to_string()).collect();

    let ((found, held), seen) = with_server(1, || {
        let thing = Note::query().filter(Note::ID.eq(1)).all()?;
        assert!(thing.is_empty());
        let resource = acloud::sharing::Resource::new("acloud", "note", 1);
        let team = Grantee::Group("3".to_owned());
        resource.register_shared(&[
            (Grantee::User(me()?.id), &["view", "share"]),
            (team, &["view"]),
        ])?;
        Ok((
            resource.who_may("view", &people)?,
            accessible("note", "view")?,
        ))
    })?;

    assert_eq!(found, people);
    assert_eq!(held[0].actions, ["view"]);
    assert_eq!(seen.shared_with, 2);
    assert_eq!(
        seen.asked[..3],
        ["allowed for 100", "allowed for 100", "allowed for 50"]
    );
    Ok(())
}
