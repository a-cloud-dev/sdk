use acloud::collections::{self, Details, Role};
use acloud::events::Event;
use acloud::jobs::Job;
use acloud::mail::Draft;
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::sharing::{self, Grantee, Resource};
use acloud::{
    Error, blobs, db, fetch, files, live, mail, notifications, search, secrets, webhooks,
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
        "collections" => collection(function),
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

fn collection(function: &str) -> Result<()> {
    let details = Details::default();
    match function {
        "apply" => collections::Batch::new().apply().map(drop),
        "create" => collections::create(&details).map(drop),
        "delete" => collections::delete("c"),
        "update" => collections::update("c", &details).map(drop),
        "grant" => collections::grant("c", &Grantee::Everyone, Role::View).map(drop),
        "leave" => collections::leave("c"),
        "revoke" => collections::revoke("c", "1"),
        _ => unnamed(),
    }
}

fn content(function: &str) -> Result<()> {
    let blob = blobs::Blob::handed("1".into(), "a.txt".into(), "text/plain".into(), 1);
    match function {
        "create" => files::create("f", "a.txt", &blob).map(drop),
        "replace" => files::replace("1", &blob, "v").map(drop),
        "set-preview" => files::set_preview("1", &blob, "v"),
        "changed" => live::changed(&thing()),
        "clear" => thing().live().clear(),
        "guard" => thing().live().guard().set(),
        "revert" => thing().live().revert().map(drop),
        "seed" => thing().live().seed("state").map(drop),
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
        "secrets.set" => secrets::set_for("key", "value", "a.test"),
        "secrets.remove" => secrets::remove("key"),
        "webhooks.open" => webhooks::open("a", 1).map(drop),
        "webhooks.set-secret" => webhooks::set_secret("a", 1, "s"),
        "webhooks.close" => webhooks::close("a", 1),
        "sql.execute" => db::statement("delete from note").execute().map(drop),
        _ => unnamed(),
    }
}
