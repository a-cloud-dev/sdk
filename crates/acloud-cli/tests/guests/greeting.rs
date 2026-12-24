#![cfg(target_family = "wasm")]
wit_bindgen::generate!({
    path: ["SDK/wit/platform", "SDK/wit/http", "SDK/wit/service", "SDK/crates/acloud/wit"],
    world: "acloud:sdk/plugin@0.1.0",
    generate_all,
});

use exports::acloud::http::handler::{Guest, Request, Response};

struct Plugin;

impl Guest for Plugin {
    fn handle(_request: Request) -> Response {
        Response {
            status: 200,
            headers: Vec::new(),
            body: exports::acloud::http::handler::AnswerBody::Bytes(b"\"WORD\"".to_vec()),
        }
    }
}

export!(Plugin);
