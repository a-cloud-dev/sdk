use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::time::Duration;

use serde_json::Value;
use ureq::http::{Response, header};

use crate::Result;
use crate::messages::dev as messages;

const PATIENCE: Duration = Duration::from_secs(600);
const TOKEN_COOKIE: &str = "XSRF-TOKEN";

pub type Cookies = BTreeMap<String, String>;

pub struct Answer {
    pub status: u16,
    pub location: String,
    pub body: Value,
}

impl Answer {
    pub fn reason(&self) -> String {
        let first = self.body["errors"]
            .as_object()
            .and_then(|errors| errors.values().next())
            .and_then(|found| found.as_str().or_else(|| found[0].as_str()));
        let message = first.or_else(|| self.body["message"].as_str());
        match message {
            Some(message) if self.status < 500 => message.to_owned(),
            Some(message) => format!("{message} (answer {}, see its log)", self.status),
            None => format!("answer {}", self.status),
        }
    }

    pub fn is_busy(&self) -> bool {
        matches!(self.status, 429 | 502 | 503 | 504)
    }

    pub fn is_done(&self) -> bool {
        (200..400).contains(&self.status) && !self.location.ends_with("/login")
    }
}

pub struct Session {
    agent: ureq::Agent,
    pub server: String,
    pub cookies: Cookies,
}

fn percent_decoded(text: &str) -> String {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&first, tail)) = rest.split_first() {
        let code = (first == b'%')
            .then(|| tail.get(..2))
            .flatten()
            .and_then(|hex| std::str::from_utf8(hex).ok())
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match code {
            Some(byte) => {
                bytes.push(byte);
                rest = &tail[2..];
            }
            None => {
                bytes.push(first);
                rest = tail;
            }
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// A server that is there and broke off is busy; one that refuses the
/// connection is not running.
fn may_pass(error: &ureq::Error) -> bool {
    match error {
        ureq::Error::Io(cause) => cause.kind() != ErrorKind::ConnectionRefused,
        ureq::Error::Timeout(_) => true,
        _ => false,
    }
}

fn props_in(html: &str) -> Value {
    html.split_once("type=\"application/json\">")
        .and_then(|(_, rest)| rest.split_once("</script>"))
        .and_then(|(data, _)| serde_json::from_str::<Value>(data).ok())
        .map_or(Value::Null, |mut page| page["props"].take())
}

impl Session {
    pub fn new(server: &str, cookies: Cookies) -> Self {
        let agent = ureq::Agent::config_builder()
            .max_redirects(0)
            .max_redirects_will_error(false)
            .http_status_as_error(false)
            .timeout_global(Some(PATIENCE))
            .proxy(None)
            .build()
            .into();
        Self {
            agent,
            server: server.to_owned(),
            cookies,
        }
    }

    fn headers(&self) -> (String, String) {
        let jar: Vec<String> = self
            .cookies
            .iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect();
        let token = self
            .cookies
            .get(TOKEN_COOKIE)
            .map(|value| percent_decoded(value))
            .unwrap_or_default();
        (jar.join("; "), token)
    }

    fn keep(&mut self, response: &Response<ureq::Body>) {
        for header in response.headers().get_all(header::SET_COOKIE) {
            let pair = header.to_str().unwrap_or_default().split(';').next();
            if let Some((name, value)) = pair.and_then(|pair| pair.split_once('=')) {
                self.cookies
                    .insert(name.trim().to_owned(), value.trim().to_owned());
            }
        }
    }

    fn unanswered(&self, error: ureq::Error) -> crate::Failure {
        let passing = may_pass(&error);
        messages::unreachable(&self.server, error).passing(passing)
    }

    fn read(
        &mut self,
        sent: std::result::Result<Response<ureq::Body>, ureq::Error>,
    ) -> Result<Answer> {
        let mut response = sent.map_err(|e| self.unanswered(e))?;
        self.keep(&response);
        let location = response
            .headers()
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        let text = response.body_mut().read_to_string().unwrap_or_default();
        Ok(Answer {
            status: response.status().as_u16(),
            location,
            body: serde_json::from_str(&text).unwrap_or(Value::Null),
        })
    }

    pub fn get(&mut self, path: &str) -> Result<Answer> {
        let (cookies, _) = self.headers();
        let sent = self
            .agent
            .get(format!("{}{path}", self.server))
            .header("Accept", "application/json")
            .header("Cookie", cookies)
            .call();
        self.read(sent)
    }

    fn send(
        &mut self,
        request: ureq::RequestBuilder<ureq::typestate::WithBody>,
        body: &Value,
    ) -> Result<Answer> {
        let (cookies, token) = self.headers();
        let sent = request
            .header("Accept", "application/json")
            .header("Content-Type", "application/json")
            .header("Cookie", cookies)
            .header("X-XSRF-TOKEN", token)
            .send(body.to_string());
        self.read(sent)
    }

    pub fn post(&mut self, path: &str, body: &Value) -> Result<Answer> {
        let request = self.agent.post(format!("{}{path}", self.server));
        self.send(request, body)
    }

    pub fn put(&mut self, path: &str, body: &Value) -> Result<Answer> {
        let request = self.agent.put(format!("{}{path}", self.server));
        self.send(request, body)
    }

    /// Reads a page or a file as it is, the way a browser gets it.
    pub fn open(&mut self, path: &str) -> Result<(u16, String)> {
        let (cookies, _) = self.headers();
        let sent = self
            .agent
            .get(format!("{}{path}", self.server))
            .header("Cookie", cookies)
            .call();
        self.text(sent)
    }

    /// What the server put into a page for the browser to draw, `null` for
    /// anything that is no page.
    pub fn props(&mut self, path: &str) -> Result<Value> {
        let (status, html) = self.open(path)?;
        let answer = Answer {
            status,
            location: String::new(),
            body: props_in(&html),
        };
        if answer.is_busy() {
            let refused = messages::server_refused("show its page", &answer.reason());
            return Err(refused.passing(true));
        }
        Ok(answer.body)
    }

    /// Sends bytes with headers of their own, as an upload does.
    pub fn send_bytes(
        &mut self,
        path: &str,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> Result<(u16, String)> {
        let (cookies, token) = self.headers();
        let mut request = self
            .agent
            .post(format!("{}{path}", self.server))
            .header("Cookie", cookies)
            .header("X-XSRF-TOKEN", token);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let sent = request.send(body);
        self.text(sent)
    }

    fn text(
        &mut self,
        sent: std::result::Result<Response<ureq::Body>, ureq::Error>,
    ) -> Result<(u16, String)> {
        let mut response = sent.map_err(|e| self.unanswered(e))?;
        self.keep(&response);
        let text = response.body_mut().read_to_string().unwrap_or_default();
        Ok((response.status().as_u16(), text))
    }
}

#[cfg(test)]
mod tests {
    use std::io::ErrorKind;
    use std::net::TcpListener;

    use super::{Session, may_pass, props_in};

    #[test]
    fn a_page_says_what_it_draws_and_anything_else_says_nothing() {
        let page = r#"<p></p><script type="application/json">{"props":{"at":1}}</script>"#;

        assert_eq!(props_in(page)["at"], 1);
        assert!(props_in("<p>Not found</p>").is_null());
    }

    #[test]
    fn a_server_that_breaks_off_is_tried_again() -> std::io::Result<()> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let address = format!("http://{}", listener.local_addr()?);
        let dropping = std::thread::spawn(move || drop(listener.accept()));

        let broken_off = Session::new(&address, Default::default()).get("/up").err();
        assert!(dropping.join().is_ok());

        assert!(broken_off.is_some_and(|failure| failure.passing));
        Ok(())
    }

    #[test]
    fn a_server_that_is_not_running_is_not() {
        let refused = ureq::Error::Io(ErrorKind::ConnectionRefused.into());

        assert!(!may_pass(&refused));
    }
}
