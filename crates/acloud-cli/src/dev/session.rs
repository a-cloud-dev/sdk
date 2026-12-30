use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use ureq::http::{HeaderMap, Response, header};

use crate::messages::dev as messages;
use crate::messages::stack::interrupted;
use crate::{Result, stop};

const PATIENCE: Duration = Duration::from_secs(600);
const FAREWELL: Duration = Duration::from_secs(5);
const TOKEN_COOKIE: &str = "XSRF-TOKEN";
const CONFIRM: &str = "/account/security/confirm";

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

    fn asks_to_confirm(&self) -> bool {
        self.body["code"] == "confirmation_required"
    }

    pub fn is_busy(&self) -> bool {
        matches!(self.status, 429 | 502 | 503 | 504)
    }

    pub fn is_done(&self) -> bool {
        (200..400).contains(&self.status) && !self.location.ends_with("/login")
    }
}

type Sent = std::result::Result<Response<ureq::Body>, ureq::Error>;

struct Received {
    status: u16,
    headers: HeaderMap,
    text: String,
}

impl From<Response<ureq::Body>> for Received {
    fn from(mut response: Response<ureq::Body>) -> Self {
        Self {
            status: response.status().as_u16(),
            headers: response.headers().clone(),
            text: response.body_mut().read_to_string().unwrap_or_default(),
        }
    }
}

impl From<Received> for Answer {
    fn from(received: Received) -> Self {
        let location = received.headers.get(header::LOCATION);
        let location = location.and_then(|value| value.to_str().ok());
        Self {
            status: received.status,
            location: location.unwrap_or_default().to_owned(),
            body: serde_json::from_str(&received.text).unwrap_or(Value::Null),
        }
    }
}

pub struct Session {
    agent: ureq::Agent,
    pub server: String,
    pub cookies: Cookies,
    until: Option<Instant>,
    was_left: bool,
    own_password: Option<String>,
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
            until: None,
            was_left: false,
            own_password: None,
        }
    }

    /// Only for a server this tool started, with the password it made itself.
    pub fn confirms_with(&mut self, password: &str) {
        self.own_password = Some(password.to_owned());
    }

    /// From now on only a short wait for an answer, also after Ctrl-C.
    pub fn hurry(&mut self) {
        self.until = Some(Instant::now() + FAREWELL);
    }

    /// Whether Ctrl-C came while the server still owed an answer.
    pub fn was_left(&self) -> bool {
        self.was_left
    }

    fn is_over(&self) -> bool {
        match self.until {
            Some(until) => Instant::now() >= until,
            None => stop::requested(),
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

    fn keep(&mut self, headers: &HeaderMap) {
        for header in headers.get_all(header::SET_COOKIE) {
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

    /// Asks beside, so that Ctrl-C does not have to wait for the answer.
    fn answered(&mut self, ask: impl FnOnce() -> Sent + Send + 'static) -> Result<Received> {
        let answer = stop::beside(|| ask().map(Received::from), || self.is_over());
        self.was_left |= answer.is_none();
        let answer = answer.ok_or_else(interrupted)?;
        let received = answer.map_err(|e| self.unanswered(e))?;
        self.keep(&received.headers);
        Ok(received)
    }

    pub fn get(&mut self, path: &str) -> Result<Answer> {
        let (cookies, _) = self.headers();
        let request = self
            .agent
            .get(format!("{}{path}", self.server))
            .header("Accept", "application/json")
            .header("Cookie", cookies);
        self.answered(|| request.call()).map(Answer::from)
    }

    fn send(
        &mut self,
        request: ureq::RequestBuilder<ureq::typestate::WithBody>,
        body: &Value,
    ) -> Result<Answer> {
        let (cookies, token) = self.headers();
        let request = request
            .header("Accept", "application/json")
            .header("Content-Type", "application/json")
            .header("Cookie", cookies)
            .header("X-XSRF-TOKEN", token);
        let body = body.to_string();
        self.answered(|| request.send(body)).map(Answer::from)
    }

    fn post_once(&mut self, path: &str, body: &Value) -> Result<Answer> {
        let request = self.agent.post(format!("{}{path}", self.server));
        self.send(request, body)
    }

    fn put_once(&mut self, path: &str, body: &Value) -> Result<Answer> {
        let request = self.agent.put(format!("{}{path}", self.server));
        self.send(request, body)
    }

    /// a.cloud takes a confirmation for five minutes, a run of `dev` lasts longer.
    fn write(
        &mut self,
        once: fn(&mut Self, &str, &Value) -> Result<Answer>,
        path: &str,
        body: &Value,
    ) -> Result<Answer> {
        let answer = once(self, path, body)?;
        let password = self.own_password.as_ref();
        let Some(password) = password.filter(|_| answer.asks_to_confirm()) else {
            return Ok(answer);
        };
        let proof = json!({ "currentPassword": password });
        let confirmed = self.post_once(CONFIRM, &proof)?;
        if !confirmed.is_done() {
            return Ok(confirmed);
        }
        once(self, path, body)
    }

    pub fn post(&mut self, path: &str, body: &Value) -> Result<Answer> {
        self.write(Self::post_once, path, body)
    }

    pub fn put(&mut self, path: &str, body: &Value) -> Result<Answer> {
        self.write(Self::put_once, path, body)
    }

    /// Reads a page or a file as it is, the way a browser gets it.
    pub fn open(&mut self, path: &str) -> Result<(u16, String)> {
        let (cookies, _) = self.headers();
        let request = self
            .agent
            .get(format!("{}{path}", self.server))
            .header("Cookie", cookies);
        let received = self.answered(|| request.call())?;
        Ok((received.status, received.text))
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
        let body = body.to_vec();
        let received = self.answered(move || request.send(&body[..]))?;
        Ok((received.status, received.text))
    }
}

#[cfg(test)]
mod tests {
    use std::io::ErrorKind;
    use std::net::TcpListener;
    use std::sync::mpsc::channel;
    use std::time::{Duration, Instant};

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
    fn an_answer_that_takes_too_long_is_not_waited_for() -> std::io::Result<()> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let address = format!("http://{}", listener.local_addr()?);
        let mut session = Session::new(&address, Default::default());
        session.until = Some(Instant::now() + Duration::from_millis(200));
        let (sender, ended) = channel();

        std::thread::spawn(move || sender.send((session.get("/up").err(), session.was_left())));

        let (failure, was_left) = ended
            .recv_timeout(Duration::from_secs(20))
            .map_err(std::io::Error::other)?;
        assert!(failure.is_some_and(|failure| !failure.passing));
        assert!(was_left);
        Ok(())
    }

    #[test]
    fn a_server_that_is_not_running_is_not() {
        let refused = ureq::Error::Io(ErrorKind::ConnectionRefused.into());

        assert!(!may_pass(&refused));
    }
}
