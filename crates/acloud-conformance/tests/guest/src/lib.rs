use acloud::prelude::*;

#[derive(Table)]
pub struct Note {
    pub id: Id,
    pub title: String,
    pub at: Timestamp,
    pub code: Uuid,
    pub tags: Json<Vec<String>>,
}

#[get("/stamp", read_only)]
fn stamp() -> Result<Json<(Timestamp, Uuid)>> {
    Ok(Json((Timestamp::now(), Uuid::random())))
}

#[get("/mine", read_only)]
fn mine() -> Result<Json<Vec<Note>>> {
    let notes = Note::query().allowed_to("view")?.all()?;
    acloud::log::info!("{} notes", notes.len());
    Ok(Json(notes))
}

#[post("/team/{id}")]
fn team(id: Id) -> Result<()> {
    let thing = acloud::sharing::Resource::new("guest", "note", id);
    let owner = Grantee::User(me()?.id);
    thing.register_shared(&[(owner, &["view", "share"])])?;
    let asked: Vec<String> = (0..150).map(|at| at.to_string()).collect();
    thing.who_may("view", &asked)?;
    Ok(())
}

#[acloud::view]
struct Board {
    title: String,
    count: usize,
}

#[post("/everything")]
fn everything() -> Result<Json<String>> {
    let blob = acloud::blobs::store("a.txt", "text/plain", b"hi")?;
    blob.keep()?;
    let entry = acloud::files::create("7", "a.txt", &blob)?;
    let text = acloud::files::open(&entry.id)?.bytes()?;
    let about = acloud::Subject::new("note", 4);
    NOTED.publish("4".parse::<Id>()?)?;
    acloud::live::changed(&about)?;
    acloud::search::remove(&["1".to_owned()])?;
    acloud::notifications::Notification::new("added", &about, "/")
        .about(acloud::Subject::new("page", 2))
        .send(&["7".to_owned()])?;
    let changed = acloud::db::statement(r#"UPDATE "note" SET "title" = $1"#)
        .bind("x".to_owned())
        .execute()?;
    let shown = acloud::render::document(
        "report",
        &"text",
        &[blob],
        acloud::render::Format::Docx,
    )?;
    acloud::directory::lookup(&[Grantee::User("3".to_owned())])?;
    acloud::log::info!("{} {changed}", shown.id);
    work::COUNT.key("k").enqueue(&5)?;
    acloud::secrets::set_for("key", "value", "api.example.org")?;
    let reply = acloud::fetch::get("https://example.org/").bearer("key").send()?;
    let people = acloud::directory::find("Grace", 3)?;
    let missing = acloud::files::get("nothing").map_err(|error| error.kind().status());
    Ok(Json(format!(
        "{} {} {} {:?}",
        String::from_utf8_lossy(&text),
        reply.status,
        people[0].name,
        missing.err()
    )))
}

#[post("/calendars")]
fn calendars() -> Result<Json<String>> {
    use acloud::Timestamp;
    use acloud::collections::scheduling::{self, Rsvp};
    use acloud::collections::{self, Batch, Kind};

    let calendar = collections::all(Kind::Calendar)?.remove(0);
    let at = |seconds| Timestamp::from_unix_seconds(seconds);
    let span = collections::between(&[&calendar.id], at(60), at(120), None)?;
    let found = span.objects.first().ok_or_else(Error::not_found)?;
    Batch::new()
        .add(&calendar.id, "n", "data")
        .remove(found)
        .move_to(found, "c2")
        .apply()?;
    scheduling::respond(&found.key, Rsvp::Tentative)?;
    let named = scheduling::addresses(&["3"])?;
    if named != ["3"] || scheduling::my_addresses()?.is_empty() {
        return Err(Error::not_found());
    }
    let times = scheduling::free_busy(&["3"], at(60), at(120))?;
    let end = span.occurrences[0].end.unix_seconds();
    Ok(Json(format!(
        "{} {end} {}",
        calendar.name, times[0].spans[0].tentative
    )))
}

#[acloud::on_alarm]
fn ring(alarm: acloud::collections::Alarm) -> acloud::Result<()> {
    acloud::log::info!("ring {} {}", alarm.person, alarm.title);
    Ok(())
}

#[acloud::jobs]
mod work {
    #[job]
    fn count(upto: u32) -> acloud::Result<()> {
        acloud::log::info!("counted {upto} at try {}", acloud::jobs::attempt());
        Ok(())
    }
}

/// What `acloud-plugin add projects` writes.
mod projects {
    use acloud::events::{Elsewhere, Event};

    pub const ITEM_CHANGED: Event<Elsewhere> = Event::of_peer("projects", "item-changed", "item");
}

/// A note was noted.
#[acloud::event]
pub const NOTED: acloud::events::Event<Note>;

#[acloud::events]
mod heard {
    use super::projects;

    #[on(projects::ITEM_CHANGED)]
    fn item_changed(event: acloud::events::Delivery) -> acloud::Result<()> {
        acloud::log::info!("{} {}", event.subject.kind, event.subject.id);
        Ok(())
    }
}

#[acloud::search_source]
fn entries(after: Option<String>, _limit: u32) -> Result<acloud::search::Batch> {
    Ok(acloud::search::Batch {
        entries: Vec::new(),
        next: after,
    })
}

#[acloud::pages]
mod screens {
    use acloud::pages::{Answer, show};
    use acloud::prelude::*;

    use super::Board;

    #[get("/board/{title}", read_only)]
    fn board(title: String) -> Result<Answer> {
        let count = acloud::pages::files().len();
        let visitor = acloud::pages::visitor().unwrap_or_default();
        let page = show(&Board {
            title: format!("{title}{visitor}"),
            count,
        })?;
        let blob = acloud::pages::files().remove(0);
        let about = acloud::Subject::new("board", 1);
        Ok(page
            .file("cover", &blob, acloud::pages::Presentation::Download)
            .watch(about, &["count"]))
    }
}

#[acloud::shell]
mod frame {
    #[badge]
    fn waiting() -> acloud::Result<u32> {
        Ok(3)
    }
}
