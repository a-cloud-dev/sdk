use acloud::events::{Event, Heard as _};
use acloud::farewell::{Decided, Farewell, Thing, leave_later};
use acloud::jobs::Job;
use acloud::mail::Draft;
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::sharing::{self, Grantee, Resource};
use acloud::{
    Error, Subject, blobs, db, fetch, files, live, mail, notifications, profiles, search, secrets,
    webhooks,
};

#[derive(Table)]
pub struct Note {
    id: Id,
}

const JOB: Job<()> = Job::new("tidy");
const EVENT: Event<Note> = Event::declared("notes", "changed");

pub fn call(name: &str, upload: Result<blobs::Upload>) -> Result<()> {
    let (interface, function) = name.split_once('.').unwrap_or((name, ""));
    match interface {
        "authorization" => authorization(function),
        "blobs" => blob(function, upload),
        "farewells" => farewell(function),
        "files" | "live" => content(function),
        "mail-submission" => mailing(function),
        _ => other(name),
    }
}

pub fn fetch(request: fetch::Request) -> Result<()> {
    request.send().map(drop)
}

fn unnamed<T>() -> Result<T> {
    Err(Error::internal("the test makes no such call"))
}

fn thing() -> Resource {
    Resource::new("notes", "note", 1)
}

fn authorization(function: &str) -> Result<()> {
    let friend = Grantee::Everyone;
    match function {
        "grant" => thing().share(&friend, &["view"]).map(drop),
        "register" => thing().register(),
        "register-shared" => thing().register_shared(&[]),
        "revoke" => sharing::revoke(1),
        "transfer" => thing().transfer("anna"),
        "unregister" => thing().unregister(),
        _ => unnamed(),
    }
}

fn blob(function: &str, upload: Result<blobs::Upload>) -> Result<()> {
    match function {
        "[static]upload.create" => blobs::create("a.txt", "text/plain").map(drop),
        "[method]upload.write" => upload?.write(b"a"),
        "[static]upload.finish" => upload?.finish().map(drop),
        "keep" => blobs::keep("1"),
        "release" => blobs::release("1"),
        _ => unnamed(),
    }
}

fn content(function: &str) -> Result<()> {
    let blob = blobs::Blob::handed("1".into(), "a.txt".into(), "text/plain".into(), 1);
    match function {
        "create" => files::create("f", "a.txt", &blob).map(drop),
        "replace" => files::replace("1", &blob, "v").map(drop),
        "replace-end" => files::replace_end("1", 1, &blob, "v").map(drop),
        "set-preview" => files::set_preview("1", &blob, "v"),
        "changes" => files::changes(None, None, 1).map(drop),
        "changed" => live::changed(&thing()),
        "changed-all" => live::changed_all(&[&thing()]),
        "clear" => thing().live().clear(),
        "guard" => thing().live().guard().set(),
        "revert" => thing().live().revert().map(drop),
        "seed" => thing().live().seed("state").map(drop),
        "tell" => acloud::service::tell("door", "ada"),
        _ => unnamed(),
    }
}

fn mailing(function: &str) -> Result<()> {
    let draft = Draft::from("anna@a.test");
    match function {
        "cancel" => mail::cancel("1").map(drop),
        "send" => draft.send("k").map(drop),
        _ => unnamed(),
    }
}

fn farewell(function: &str) -> Result<()> {
    let of = Subject::new("person", 7);
    let (source, name) = ("platform".into(), "person.removed".into());
    let delivery = Delivery::handed("1".into(), source, name, of, Timestamp::now());
    let gone = Farewell::heard(delivery)?;
    let thing = Thing::handed("note".into(), "1".into(), true, Vec::new());
    match function {
        "hand-over" => gone.hand_over(&thing, "8"),
        "unregister" => gone.unregister(&thing),
        "leave" => gone.leave(&thing, "a", 1),
        "leave-later" => leave_later(&Resource::new("notes", "note", 1), "a", None),
        "settled" => Decided::confirm("1"),
        _ => unnamed(),
    }
}

fn other(name: &str) -> Result<()> {
    match name {
        #[cfg(feature = "drafts")]
        "render.document" => {
            use acloud::render::{Format, document};
            document("a", &(), &[], Format::Pdf).map(drop)
        }
        "events.publish" => EVENT.publish(&Note { id: "1".parse()? }),
        "jobs.cancel" => JOB.cancel("k").map(drop),
        "jobs.enqueue" => JOB.enqueue(&()),
        "notifications.send" => Notification::new("new", &thing(), "/")
            .send_to_everyone()
            .map(drop),
        "notifications.withdraw" => notifications::withdraw(&thing()),
        "search.put" => search::put(&[]),
        "search.remove" => search::remove(&[]),
        "profiles.set-position" => profiles::change("3").title("Cook").save(),
        "secrets.set" => secrets::set_for("key", "value", "a.test"),
        "secrets.set-mine" => secrets::set_mine("key", "value", "a.test"),
        "secrets.public-key" => secrets::public_key("key").map(drop),
        "secrets.remove" => secrets::remove("key"),
        "webhooks.open" => webhooks::open("a", 1).map(drop),
        "webhooks.set-secret" => webhooks::set_secret("a", 1, "s"),
        "webhooks.close" => webhooks::close("a", 1),
        "sql.execute" => db::statement("delete from note").execute().map(drop),
        _ => unnamed(),
    }
}
