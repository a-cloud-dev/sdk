use serde::{Deserialize, Serialize};

wit_bindgen::generate!({
    path: ["SDK/wit/platform", "SDK/wit/http", "SDK/wit/service", "SDK/crates/acloud/wit"],
    world: "acloud:sdk/plugin@0.1.0",
    generate_all,
});

use acloud::platform::{sql, transactions};
use exports::acloud::http::handler::{
    AnswerBody, Content, Guest, Header, Method, Request, Response,
};

#[derive(Serialize)]
struct Note {
    id: i64,
    title: String,
    done: bool,
}

#[derive(Deserialize)]
struct NewNote {
    title: String,
    #[serde(default)]
    done: bool,
}

const LIST: &str = "SELECT \"id\", \"title\", \"done\" FROM \"note\" \
                    ORDER BY \"title\" ASC, \"id\" ASC LIMIT $1 OFFSET $2";
const SHOW: &str = "SELECT \"id\", \"title\", \"done\" FROM \"note\" WHERE \"id\" = $1";
const CREATE: &str = "INSERT INTO \"note\" (\"title\", \"done\") VALUES ($1, $2) \
                      RETURNING \"id\", \"title\", \"done\"";

fn note(row: Vec<sql::Value>) -> Option<Note> {
    let mut values = row.into_iter();
    match (values.next()?, values.next()?, values.next()?) {
        (sql::Value::Int64(id), sql::Value::Text(title), sql::Value::Boolean(done)) => {
            Some(Note { id, title, done })
        }
        _ => None,
    }
}

fn notes(statement: &str, values: &[sql::Value]) -> Option<Vec<Note>> {
    let found = sql::query(statement, values).ok()?;
    found.rows.into_iter().map(note).collect()
}

fn answer(status: u16, body: Vec<u8>) -> Response {
    Response {
        status,
        headers: vec![Header {
            name: "content-type".to_owned(),
            value: "application/json".to_owned(),
        }],
        body: AnswerBody::Bytes(body),
    }
}

fn json(value: &impl Serialize) -> Response {
    match serde_json::to_vec(value) {
        Ok(body) => answer(200, body),
        Err(_) => refusal(500, "something went wrong"),
    }
}

fn refusal(status: u16, message: &str) -> Response {
    let body = serde_json::json!({ "error": message }).to_string();
    answer(status, body.into_bytes())
}

#[derive(Deserialize)]
struct Page {
    offset: Option<u32>,
    limit: Option<u32>,
}

fn list(query: &str) -> Response {
    let Ok(page) = serde_urlencoded::from_str::<Page>(query) else {
        return refusal(422, "the address is not what is expected");
    };
    let values = [
        sql::Value::Int64(page.limit.unwrap_or(50).clamp(1, 200).into()),
        sql::Value::Int64(page.offset.unwrap_or(0).into()),
    ];
    match notes(LIST, &values) {
        Some(found) => json(&found),
        None => refusal(500, "something went wrong"),
    }
}

fn show(id: &str) -> Response {
    let Ok(id) = id.parse() else {
        return refusal(404, "not found");
    };
    match notes(SHOW, &[sql::Value::Int64(id)]).and_then(|found| found.into_iter().next()) {
        Some(found) => json(&found),
        None => refusal(404, "not found"),
    }
}

fn create(body: &[u8]) -> Response {
    let Ok(new) = serde_json::from_slice::<NewNote>(body) else {
        return refusal(422, "the body is not what is expected");
    };
    if transactions::begin().is_err() {
        return refusal(500, "something went wrong");
    }
    let values = [sql::Value::Text(new.title), sql::Value::Boolean(new.done)];
    let created = notes(CREATE, &values).and_then(|found| found.into_iter().next());
    match created {
        Some(found) if transactions::commit().is_ok() => json(&found),
        _ => {
            let _ = transactions::rollback();
            refusal(500, "something went wrong")
        }
    }
}

struct Plugin;

impl Guest for Plugin {
    fn handle(request: Request) -> Response {
        let path = request.path.trim_matches('/');
        let body = match &request.body {
            Content::Bytes(bytes) => bytes.as_slice(),
            Content::Blob(_) => &[],
        };
        match (request.method, path.split_once('/')) {
            (Method::Get, None) if path == "notes" => list(&request.query),
            (Method::Post, None) if path == "notes" => create(body),
            (Method::Get, Some(("notes", id))) => show(id),
            _ => refusal(404, "not found"),
        }
    }
}

export!(Plugin);
