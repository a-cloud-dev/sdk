//! How much of a transaction each effect takes. The server counts the name, the
//! key and the effect written as JSON, so the JSON is written here the same way.

use serde_json::{Value, json};

use super::outside::{MAX_SECRETS, MAX_SECRETS_OF_PERSON};
use crate::Subject;
use crate::notifications::Notification;
use crate::search::Entry;

const MICROS: i64 = 1_000_000;

fn size(name: &str, key: Option<&str>, payload: &Value) -> usize {
    name.len() + key.map_or(0, str::len) + payload.to_string().len()
}

fn subject(about: &Subject) -> Value {
    json!({ "kind": about.kind, "id": about.id })
}

fn subjects(about: &[Subject]) -> Value {
    about.iter().map(subject).collect()
}

fn app_path(plugin: &str, path: &str) -> String {
    format!("/apps/{plugin}{path}")
}

pub(super) fn published(name: &str, about: &Subject) -> usize {
    size(name, None, &json!({ "subject": subject(about) }))
}

pub(super) fn job(name: &str, input: &str, key: Option<&str>) -> usize {
    size(name, key, &json!({ "input": input }))
}

pub(super) fn cancel(name: &str, key: &str) -> usize {
    size(name, Some(key), &Value::Null)
}

pub(super) fn withdraw(about: &Subject) -> usize {
    size("withdraw", None, &json!({ "subject": subject(about) }))
}

pub(super) fn changed(about: &Subject) -> usize {
    size("live", None, &json!({ "subject": subject(about) }))
}

pub(super) fn told(name: &str, text: &str) -> usize {
    size("tell", None, &news(name, text))
}

pub(super) fn news(name: &str, text: &str) -> Value {
    json!({ "name": name, "text": text })
}

pub(super) fn entry(plugin: &str, entry: &Entry) -> usize {
    let payload = json!({
        "about": subjects(&entry.about),
        "title": entry.title,
        "text": entry.text,
        "path": app_path(plugin, &entry.path),
        "changed_at": entry.changed_at.unix_micros().div_euclid(MICROS),
    });
    size("entry", Some(&entry.id), &payload)
}

pub(super) fn removal(id: &str) -> usize {
    size("entry", Some(id), &json!({ "removed": true }))
}

pub(super) fn notification(
    plugin: &str,
    title: &str,
    people: &[String],
    sent: &Notification,
) -> usize {
    let numbers = people
        .iter()
        .map(|id| id.parse::<i64>().unwrap_or_default());
    let details = sent.arguments.iter().cloned();
    let payload = json!({
        "recipients": numbers.collect::<Vec<_>>(),
        "kind": sent.kind,
        "title": title,
        "href": app_path(plugin, &sent.path),
        "details": details.collect::<std::collections::BTreeMap<_, _>>(),
        "about": subjects(&sent.about),
    });
    size("notify", sent.key.as_deref(), &payload)
}

pub(super) fn keep(id: &str, bytes: usize) -> usize {
    size("keep", Some(id), &json!({ "size": bytes }))
}

pub(super) fn release(id: &str) -> usize {
    size("release", Some(id), &json!({}))
}

pub(super) fn secret(name: &str, value: &str, server: &str, person: Option<&str>) -> usize {
    let most = person.map_or(MAX_SECRETS, |_| MAX_SECRETS_OF_PERSON);
    size(
        "secret",
        Some(name),
        &json!({ "sealed": value, "host": server, "person": person, "most": most }),
    )
}

pub(super) fn secret_removal(name: &str, by: Option<&str>) -> usize {
    size("secret", Some(name), &json!({ "by": by }))
}
