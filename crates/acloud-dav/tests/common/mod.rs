use std::path::Path;

use acloud::http::Response;
use acloud::serve::Served;
use acloud::testing::TestApp;

pub const HOME: &str = "/remote.php/dav/notes/1/";

pub fn app() -> TestApp {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/notes"))
        .unwrap_or_else(|error| panic!("{error}"))
}

pub fn ask(
    app: &mut TestApp,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> Response {
    let served = Served {
        method: method.to_owned(),
        path: path.to_owned(),
        query: String::new(),
        headers: headers
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect(),
        body: body.as_bytes().to_vec(),
        upload: None,
    };
    app.served(served).unwrap_or_else(|error| panic!("{error}"))
}

pub fn text(response: &Response) -> String {
    String::from_utf8_lossy(&response.body).into_owned()
}

pub fn header<'a>(response: &'a Response, name: &str) -> &'a str {
    let found = response.headers.iter().find(|(key, _)| key == name);
    found.map_or("", |(_, value)| value.as_str())
}

pub fn write(app: &mut TestApp, name: &str, body: &str) -> String {
    let answer = ask(app, "PUT", &format!("{HOME}{name}"), &[], body);
    assert_eq!(answer.status, 201, "{}", text(&answer));
    header(&answer, "etag").to_owned()
}
