use serde_json::{Value, json};

use super::session::{Answer, Session};
use crate::Result;
use crate::messages::dev as messages;

const ATTEMPTS: usize = 3;

pub struct Source {
    id: String,
}

fn refused(step: &str, answer: &Answer) -> crate::Failure {
    messages::server_refused(step, &answer.reason()).passing(answer.is_busy())
}

/// The source the store lists for this address.
fn source_at(store: &Value, url: &str) -> Option<String> {
    let listed = store["store"]["registries"].as_array()?;
    let ours = listed.iter().find(|source| source["url"] == url)?;
    Some(ours["id"].as_str()?.to_owned())
}

pub fn register(session: &mut Session, plugin: &str, url: &str, key: &str) -> Result<Source> {
    let body = json!({
        "name": format!("Development {plugin}"),
        "url": url,
        "publicKeyEd25519": key,
    });
    let added = session.post("/admin/store/registries", &body)?;
    if !added.is_done() {
        return Err(refused("add the development source", &added));
    }
    let store = session.props("/admin/store")?;
    let id = source_at(&store, url).ok_or_else(|| messages::source_not_listed(url))?;
    let path = format!("/admin/store/registries/{id}/component-trust");
    let trusted = session.put(&path, &json!({ "trusted": true }))?;
    if !trusted.is_done() {
        return Err(refused("trust your key", &trusted));
    }
    Ok(Source { id })
}

const OFFER_CHANGED: &str = "the offer has changed";

/// A conflict that brings no offer: the server's reason, or else what it usually means.
fn without_offer(plugin: &str, answer: &Answer) -> crate::Failure {
    match answer.body["message"].as_str() {
        Some(OFFER_CHANGED) | None => messages::installed_from_elsewhere(plugin),
        Some(_) => refused("install the plugin", answer),
    }
}

fn connections(offer: &Value) -> Vec<Value> {
    offer["connections"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|view| view["edge"].clone())
        .collect()
}

fn permissions(offer: &Value) -> Vec<Value> {
    offer["permissions"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|view| view["permission"].clone())
        .collect()
}

/// The events the plugin may hear, as far as this server has them.
fn subscriptions(offer: &Value) -> Vec<Value> {
    offer["subscriptions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|view| view["isAvailable"] == true)
        .map(|view| view["subscription"].clone())
        .collect()
}

fn choices(offer: &Value) -> Result<Vec<Value>> {
    let open = offer["choices"].as_array().into_iter().flatten();
    let mut picked = Vec::new();
    for choice in open.filter(|choice| choice["required"] == true) {
        let interface = choice["interface"].as_str().unwrap_or_default();
        match choice["candidates"].as_array().map(Vec::as_slice) {
            Some([only]) => picked.push(json!({
                "interface": interface,
                "provider": only["edge"]["provider"],
            })),
            _ => return Err(messages::needs_choice(interface)),
        }
    }
    Ok(picked)
}

fn announce(offer: &Value) {
    let new: Vec<&str> = offer["permissions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|view| view["isNew"] == true)
        .filter_map(|view| view["permission"]["capability"].as_str())
        .collect();
    if !new.is_empty() {
        println!("Newly allowed on your a.cloud: {}", new.join(", "));
    }
}

impl Source {
    fn sync(&self, session: &mut Session) -> Result<()> {
        let path = format!("/admin/store/registries/{}/sync", self.id);
        let answer = session.post(&path, &json!({}))?;
        if answer.is_done() {
            Ok(())
        } else {
            Err(refused("read the new version", &answer))
        }
    }

    pub fn withdraw(&self, session: &mut Session) -> Result<()> {
        self.sync(session)
    }

    pub fn install(&self, session: &mut Session, plugin: &str, sha256: &str) -> Result<()> {
        self.sync(session)?;
        let mut body = json!({
            "registryId": self.id,
            "sha256": sha256,
            "expectedRevision": 0,
            "permissions": [],
            "connections": [],
            "subscriptions": [],
            "turnOn": true,
        });
        let path = format!("/store/apps/{plugin}/install");
        let mut last = None;
        for _ in 0..ATTEMPTS {
            let answer = session.post(&path, &body)?;
            if answer.is_done() {
                return Ok(());
            }
            let offer = &answer.body;
            if answer.status != 409 {
                return Err(refused("install the plugin", &answer));
            }
            if offer["revision"].is_null() {
                return Err(without_offer(plugin, &answer));
            }
            announce(offer);
            body["expectedRevision"] = offer["revision"].clone();
            body["permissions"] = Value::Array(permissions(offer));
            body["connections"] = Value::Array(connections(offer));
            body["subscriptions"] = Value::Array(subscriptions(offer));
            let picked = choices(offer)?;
            if !picked.is_empty() {
                body["choices"] = Value::Array(picked);
            }
            last = Some(answer);
        }
        let reason = last.map_or_else(String::new, |answer| answer.reason());
        Err(messages::server_refused("install the plugin", &reason))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Answer, source_at, subscriptions, without_offer};

    fn conflict(message: &str) -> Answer {
        Answer {
            status: 409,
            location: String::new(),
            body: json!({ "message": message }),
        }
    }

    #[test]
    fn the_source_is_found_by_its_address() {
        let store = json!({ "store": { "registries": [
            { "id": "main", "url": "https://apps.example/index.json" },
            { "id": "development-notes", "url": "http://127.0.0.1:7/index.json" },
        ] } });

        let ours = source_at(&store, "http://127.0.0.1:7/index.json");

        assert_eq!(ours.as_deref(), Some("development-notes"));
        assert_eq!(source_at(&store, "http://127.0.0.1:8/index.json"), None);
    }

    #[test]
    fn a_refusal_without_an_offer_keeps_the_reason_of_the_server() {
        let said = without_offer("notes", &conflict("the data is newer")).to_string();
        let changed = without_offer("notes", &conflict("the offer has changed")).to_string();

        assert!(said.contains("the data is newer"), "{said}");
        assert!(changed.contains("from another source"), "{changed}");
    }

    #[test]
    fn only_events_the_server_has_are_confirmed() {
        let heard = json!({ "consumer": "a", "consumerDigest": "d", "source": "b", "name": "n" });
        let offer = json!({ "subscriptions": [
            { "subscription": heard, "isAvailable": true },
            { "subscription": { "source": "gone" }, "isAvailable": false },
        ] });

        assert_eq!(subscriptions(&offer), [heard]);
        assert!(subscriptions(&json!({})).is_empty());
    }
}
