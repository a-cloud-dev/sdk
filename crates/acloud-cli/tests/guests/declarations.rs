//! Uses what the manifest is derived from.

use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::{fetch, secrets};

#[acloud::resource("view", "share")]
pub struct Folder;

#[post("/tell/{name}")]
fn tell(name: String) -> Result<Json<String>> {
    Folder::item(1).register()?;
    let id = acloud::Uuid::random();
    let now = Timestamp::now();
    log::info!("told {id} at {now:?}");
    contacts::notify([1_i64], "7")?;
    fetch::get("https://api.example.org/today").send()?;
    secrets::set_for("token", &name, "api.example.org")?;
    Notification::new("done", Subject::new("folder", 1), "/")
        .argument("title", name)
        .send(&["1".to_owned()])?;
    Ok(Json(id.to_string()))
}

#[acloud::events]
mod heard {
    use super::contacts;

    #[on(contacts::CARD_CHANGED)]
    fn changed(_about: acloud::Id) -> acloud::Result<()> {
        Ok(())
    }
}

#[acloud::jobs]
mod background {
    #[job(every = "1h")]
    fn remind() -> acloud::Result<()> {
        Ok(())
    }
}

#[acloud::tools]
mod assistant {
    #[tool(read, about(en = "Find things.", de = "Findet Dinge."))]
    fn find_things(words: String, most: Option<u32>) -> acloud::Result<String> {
        acloud::log::info!("{words} {most:?}");
        Ok(words)
    }

    #[tool(write, about = "File things.")]
    fn file_things(names: Vec<String>) -> acloud::Result<()> {
        acloud::log::info!("{names:?}");
        Ok(())
    }
}
