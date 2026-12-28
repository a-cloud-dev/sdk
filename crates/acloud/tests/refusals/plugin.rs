use acloud::jobs::Job;
use acloud::notifications;
use acloud::prelude::*;
use acloud::{blobs, directory, fetch, search, sharing};

#[acloud::resource("view", "edit", "share", live(read = "view", write = "edit"))]
struct Page;

#[derive(Table)]
pub struct Outcome {
    pub id: Id,
    pub name: String,
    pub status: i64,
}

#[acloud::jobs]
mod work {
    use acloud::prelude::*;

    #[job]
    pub fn ask(name: String) -> Result<()> {
        let status = super::run(&name)
            .err()
            .map_or(200, |error| i64::from(error.kind().status()));
        super::Outcome::insert(super::NewOutcome { name, status }).map(drop)
    }
}

#[post("/cases/{name}")]
fn case(name: String) -> Result<()> {
    run(&name)
}

#[post("/queued/{name}")]
fn queued(name: String) -> Result<()> {
    Page::item(&name).register()?;
    work::ASK.enqueue(&name)
}

#[get("/outcomes", read_only)]
fn outcomes() -> Result<Json<Vec<(String, i64)>>> {
    let all = Outcome::query().all()?;
    Ok(Json(all.into_iter().map(|o| (o.name, o.status)).collect()))
}

fn myself() -> Result<Grantee> {
    Ok(Grantee::User(me()?.id))
}

fn entry(number: usize, title: usize, text: usize) -> search::Entry {
    search::Entry {
        id: number.to_string(),
        about: vec![(&Page::item(number)).into()],
        title: "t".repeat(title),
        text: "x".repeat(text),
        path: "/".to_owned(),
        changed_at: Timestamp::now(),
    }
}

fn entries(count: usize, text: usize) -> Result<()> {
    let many: Vec<_> = (0..count).map(|number| entry(number, 1, text)).collect();
    search::put(&many)
}

fn run(name: &str) -> Result<()> {
    let page = Page::item(name);
    match name {
        "register-and-ask" => {
            page.register()?;
            page.require("view")
        }
        "an-id-of-201-bytes" => Page::item("k".repeat(201)).register(),
        "quotes-count-twice" => {
            let quoted: Vec<_> = (0..9)
                .map(|number| {
                    let text = "\"".repeat(64 * 1024);
                    search::Entry {
                        text,
                        ..entry(number, 1, 0)
                    }
                })
                .collect();
            search::put(&quoted)
        }
        "an-undeclared-job" => Job::<()>::new("ghost").enqueue(&()),
        "an-undeclared-event" => {
            Event::<Outcome>::declared("notes", "ghost").publish("1".parse::<Id>()?)
        }
        "a-title-of-301-bytes" => search::put(&[entry(1, 301, 0)]),
        "1001-things-at-once" => entries(1001, 0),
        "1-mib-at-once" => entries(17, 64 * 1024),
        "a-file-without-a-name" => blobs::store("", "text/plain", b"x").map(drop),
        "cancel-a-key-of-201-bytes" => work::ASK.cancel(&"k".repeat(201)).map(drop),
        "withdraw-an-id-of-201-bytes" => notifications::withdraw(&Page::item("k".repeat(201))),
        "fetch-another-port" => fetch::get("https://example.org:8443/").send().map(drop),
        "fetch-with-a-user-name" => fetch::get("https://me@example.org/").send().map(drop),
        "job-enters-a-room" => page.live().read().map(drop),
        "job-unregisters" => Page::item(name).unregister(),
        "job-reads-shares" => page.shares().map(drop),
        "sift-101-entries" => {
            let ids: Vec<String> = (0..101).map(|id| id.to_string()).collect();
            search::sift("harbour", &ids).map(drop)
        }
        "sift-without-a-word" => search::sift("-harbour", &[]).map(drop),
        "job-searches-the-newest" => search::newest("harbour").page(10).map(drop),
        "job-searches" => search::find("harbour", None, 10).map(drop),
        "job-finds-people" => directory::find("a", 10).map(drop),
        "job-reads-a-group" => directory::members("4", None, 10).map(drop),
        _ => shared(name),
    }
}

fn shared(name: &str) -> Result<()> {
    let page = Page::item(name);
    let mine = myself()?;
    match name {
        "share-nothing" => {
            page.register()?;
            page.share(&mine, &[]).map(drop)
        }
        "share-more-than-held" => {
            page.register_shared(&[(mine, &["view", "share"])])?;
            page.share(&Grantee::Everyone, &["view", "edit"]).map(drop)
        }
        "shared-by-nobody" => page.register_shared(&[(Grantee::Everyone, &["view"])]),
        "the-last-who-may-share" => {
            page.register_shared(&[(mine.clone(), &["view", "share"])])?;
            page.share(&mine, &["view"]).map(drop)
        }
        "revoke-what-is-not-there" => sharing::revoke(i64::MAX),
        "shares-without-a-right" => page.shares().map(drop),
        "who-may-without-a-right" => page.who_may("view", &[me()?.id]).map(drop),
        "who-may-do-the-unknown" => {
            page.register()?;
            page.who_may("fly", &[me()?.id]).map(drop)
        }
        "actions-of-an-unknown-kind" => Resource::new("notes", "ghost", 1).my_actions().map(drop),
        _ => Err(Error::not_found()),
    }
}
