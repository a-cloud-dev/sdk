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

/// The offer of exactly this edition, if the store makes it.
fn offer_of(app: &Value, plugin: &str, sha256: &str) -> Result<Value> {
    let offer = &app["offer"];
    if let Some(reason) = offer["blocked"].as_str() {
        return Err(messages::server_refused("take the plugin", reason));
    }
    if offer["sha256"] != sha256 {
        return Err(messages::installed_from_elsewhere(plugin));
    }
    Ok(offer.clone())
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

    fn accepted(&self, offer: &Value) -> Result<Value> {
        Ok(json!({
            "registryId": self.id,
            "sha256": offer["sha256"],
            "expectedRevision": offer["revision"],
            "permissions": permissions(offer),
            "connections": connections(offer),
            "subscriptions": subscriptions(offer),
            "choices": choices(offer)?,
            "turnOn": true,
        }))
    }

    /// Accepts what the store offers. A conflict means that the apps changed
    /// since the offer was made, so it is asked for again.
    pub fn install(&self, session: &mut Session, plugin: &str, sha256: &str) -> Result<()> {
        self.sync(session)?;
        let page = format!("/store/apps/{plugin}?install=1");
        let path = format!("/store/apps/{plugin}/install");
        let mut reason = String::new();
        for _ in 0..ATTEMPTS {
            let shown = session.props(&page)?;
            let offer = offer_of(&shown["app"], plugin, sha256)?;
            announce(&offer);
            let answer = session.post(&path, &self.accepted(&offer)?)?;
            if answer.is_done() {
                return Ok(());
            }
            if answer.status != 409 {
                return Err(refused("install the plugin", &answer));
            }
            reason = answer.reason();
        }
        Err(messages::server_refused("install the plugin", &reason))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{offer_of, source_at, subscriptions};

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
    fn only_the_offer_of_this_edition_is_accepted() {
        let app = json!({ "offer": { "sha256": "abc", "blocked": null } });
        let words = |sha256| offer_of(&app, "notes", sha256).map_err(|e| e.to_string());

        assert_eq!(words("abc"), Ok(app["offer"].clone()));
        assert!(words("def").is_err_and(|said| said.contains("from another source")));
    }

    #[test]
    fn what_the_server_does_not_take_is_said_in_its_words() {
        let app = json!({ "offer": { "sha256": "abc", "blocked": "the data is newer" } });

        let said = offer_of(&app, "notes", "abc").map_err(|e| e.to_string());

        assert!(said.is_err_and(|said| said.contains("the data is newer")));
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
