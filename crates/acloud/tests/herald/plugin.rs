//! One of everything a person reads a text about before approving a plugin. The
//! cloud installs it, packed by `acloud-plugin package`, in one of its own tests.

use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::serve::Served;
use acloud::{fetch, secrets, servers, webhooks};

#[acloud::resource("view")]
#[derive(Table)]
pub struct News {
    pub id: Id,
    pub title: String,
}

/// News was told.
#[event(de = "Eine Nachricht wurde erzählt.")]
pub const NEWS_TOLD: Event<News>;

#[post("/news")]
fn tell(input: Json<NewNews>) -> Result<Json<News>> {
    let news = News::insert(input)?;
    NEWS_TOLD.publish(&news)?;
    Ok(Json(news))
}

#[post("/news/{id}/spread")]
fn spread(id: Id) -> Result<Json<String>> {
    let news = News::find(id)?.ok_or_else(Error::not_found)?;
    fetch::get("https://api.example.org/today")
        .bearer("token")
        .send()?;
    for printer in servers::list("printer")? {
        fetch::post(printer.url("/print")).send()?;
    }
    webhooks::open("wire", news.id)?;
    Notification::new("told", Subject::new("news", news.id), "/")
        .argument("title", &news.title)
        .send(&[me()?.id])?;
    let claims = acloud::serde_json::json!({ "exp": Timestamp::now().unix_seconds() + 60 });
    Ok(Json(secrets::sign_jwt("pass", &claims)?))
}

#[acloud::serve]
fn read(_request: Served) -> Result<Response> {
    let titles: Vec<String> = News::query()
        .all()?
        .into_iter()
        .map(|news| news.title)
        .collect();
    Ok(Response::new(
        200,
        "text/plain; charset=utf-8",
        titles.join("\n"),
    ))
}

#[acloud::webhooks]
mod outside {
    #[webhook]
    fn wire(about: acloud::Id, _report: acloud::serde_json::Value) -> acloud::Result<()> {
        acloud::log::info!("news about {about}");
        Ok(())
    }
}

#[acloud::tools]
mod assistant {
    use super::*;

    #[tool(read, about(en = "Counts the news.", de = "Zählt die Nachrichten."))]
    fn count_news() -> Result<String> {
        Ok(News::query().count()?.to_string())
    }
}
