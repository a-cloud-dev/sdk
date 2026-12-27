use acloud::http::Response;

use crate::condition::{When, unquote};
use crate::entry::acloud_date;
use crate::refusal::{Answer, Refusal};
use crate::server::{Call, plain};
use crate::tree::Tree;
use crate::{Saved, Transfer, propfind};

fn saved(saved: &Saved) -> Response {
    let status = if saved.is_new { 201 } else { 204 };
    match &saved.etag {
        Some(etag) => plain(status, &[("etag", &format!("\"{etag}\""))]),
        None => plain(status, &[]),
    }
}

pub(crate) fn get(call: &Call<'_>, tree: &impl Tree, is_head: bool) -> Answer<Response> {
    let path = call.path();
    let file = match tree.get(&path) {
        Ok(file) => file,
        Err(refusal) if refusal.status() == 404 && tree.folder(&path).is_ok() => {
            return Err(Refusal::not_allowed("A folder cannot be downloaded"));
        }
        Err(refusal) => return Err(refusal),
    };
    let etag = format!("\"{}\"", file.etag);
    let known = call.header("if-none-match");
    if known.is_some_and(|tags| tags.split(',').any(|tag| unquote(tag) == file.etag)) {
        return Ok(plain(304, &[("etag", &etag)]));
    }
    let body = if is_head { Vec::new() } else { file.body };
    let mut response = Response::new(200, &file.content_type, body);
    response.headers.push(("etag".to_owned(), etag));
    if let Some(seconds) = file.modified {
        let date = acloud_date(seconds);
        response.headers.push(("last-modified".to_owned(), date));
    }
    Ok(response)
}

pub(crate) fn put(call: &Call<'_>, tree: &impl Tree) -> Answer<Response> {
    let when = When::of(|name| call.header(name));
    let done = tree.put(&call.path(), call.body()?, when)?;
    Ok(saved(&done))
}

pub(crate) fn delete(call: &Call<'_>, tree: &impl Tree) -> Answer<Response> {
    let when = When::of(|name| call.header(name));
    tree.delete(&call.path(), when)?;
    Ok(plain(204, &[]))
}

pub(crate) fn make(call: &Call<'_>, tree: &impl Tree) -> Answer<Response> {
    let question = call.question()?;
    let changes = propfind::changes(question.as_ref());
    tree.make(call.method(), &call.path(), &changes)?;
    Ok(plain(201, &[]))
}

pub(crate) fn transfer(call: &Call<'_>, tree: &impl Tree, is_move: bool) -> Answer<Response> {
    let destination = call
        .header("destination")
        .ok_or_else(|| Refusal::bad_request("The Destination header is required"))?;
    let elsewhere = || Refusal::forbidden("Things can only go to your own folders");
    let target = call
        .destination_below_home(destination)
        .ok_or_else(elsewhere)?;
    let target: Vec<&str> = target.iter().map(String::as_str).collect();
    let overwrite = call
        .header("overwrite")
        .is_none_or(|value| !value.trim().eq_ignore_ascii_case("f"));
    let done = tree.transfer(&call.path(), &target, Transfer { is_move, overwrite })?;
    Ok(saved(&done))
}
