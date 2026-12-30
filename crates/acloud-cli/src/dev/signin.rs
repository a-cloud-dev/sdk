use std::io::{BufRead, IsTerminal, Write};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::session::{Cookies, Session};
use crate::messages::dev as messages;
use crate::stack::secrets::Secrets;
use crate::{Result, user};

const FILE: &str = "server.json";
const CHECK: &str = "/store";
const OWN_NAME: &str = "admin";

#[derive(Default, Serialize, Deserialize)]
struct Remembered {
    server: String,
    cookies: Cookies,
}

fn file() -> Result<PathBuf> {
    Ok(user::folder()?.join(FILE))
}

fn remembered() -> Result<Remembered> {
    let text = std::fs::read_to_string(file()?).unwrap_or_default();
    Ok(serde_json::from_str(&text).unwrap_or_default())
}

pub fn remember(session: &Session) -> Result<()> {
    let kept = Remembered {
        server: session.server.clone(),
        cookies: session.cookies.clone(),
    };
    user::ensure(&user::folder()?)?;
    let text = serde_json::to_string(&kept).unwrap_or_default();
    user::replace_private(&file()?, text.as_bytes())
}

pub fn local_address(text: &str) -> Result<String> {
    let address = text.trim().trim_end_matches('/');
    let authority = address
        .strip_prefix("http://")
        .or_else(|| address.strip_prefix("https://"))
        .filter(|rest| !rest.contains(['/', '@', '?', '#']));
    let host = authority.map(|found| {
        found
            .rsplit_once(':')
            .filter(|(_, port)| port.bytes().all(|b| b.is_ascii_digit()))
            .map_or(found, |(host, _)| host)
    });
    match host {
        Some("127.0.0.1" | "localhost" | "[::1]") => Ok(address.to_owned()),
        _ => Err(messages::not_local(text)),
    }
}

fn ask(question: &str, variable: &str) -> String {
    if let Ok(value) = std::env::var(variable) {
        return value;
    }
    print!("{question}: ");
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    let _ = std::io::stdin().lock().read_line(&mut line);
    line.trim().to_owned()
}

fn ask_hidden(question: &str, variable: &str) -> String {
    let is_typed = std::env::var_os(variable).is_none() && std::io::stdin().is_terminal();
    if is_typed {
        rpassword::prompt_password(format!("{question}: ")).unwrap_or_default()
    } else {
        ask(question, variable)
    }
}

fn sign_in(session: &mut Session) -> Result<()> {
    session.cookies.clear();
    let page = session.get("/login")?;
    if page.location.ends_with("/setup") {
        return Err(messages::no_administrator_yet(&session.server));
    }
    println!("Sign in to {} as an administrator.", session.server);
    let login = ask("Name", "ACLOUD_USER");
    let password = ask_hidden("Password", "ACLOUD_PASSWORD");
    let body = json!({ "login": login, "password": password, "remember": false });
    let answer = session.post("/login", &body)?;
    if answer.location.ends_with("/login/challenge") {
        let code = ask("Code of your second factor", "ACLOUD_CODE");
        let answer = session.post("/login/challenge", &json!({ "code": code }))?;
        if !answer.is_done() {
            return Err(messages::sign_in_refused(&format!(": {}", answer.reason())));
        }
    } else if !answer.is_done() {
        return Err(messages::sign_in_refused(&format!(": {}", answer.reason())));
    }
    Ok(())
}

pub fn is_signed_in(session: &mut Session) -> Result<bool> {
    Ok(session.get(CHECK)?.status == 200)
}

fn confirm(session: &mut Session) -> Result<()> {
    match session.get(CHECK)?.status {
        200 => Ok(()),
        403 => Err(messages::not_an_administrator()),
        _ => Err(messages::sign_in_refused("")),
    }
}

pub fn connect(server: &str) -> Result<Session> {
    let before = remembered()?;
    let address = local_address(server)?;
    let cookies = if address == before.server {
        before.cookies
    } else {
        Cookies::new()
    };
    let mut session = Session::new(&address, cookies);
    if session.get(CHECK)?.status != 200 {
        sign_in(&mut session)?;
        confirm(&mut session)?;
    }
    remember(&session)?;
    Ok(session)
}

pub fn connect_own(address: &str, secrets: &Secrets) -> Result<Session> {
    let mut session = Session::new(address, Cookies::new());
    let page = session.get("/login")?;
    let answer = if page.location.ends_with("/setup") {
        session.get("/setup")?;
        let body =
            json!({ "username": OWN_NAME, "displayName": "Developer", "password": secrets.admin });
        session.post("/setup", &body)?
    } else {
        let body = json!({ "login": OWN_NAME, "password": secrets.admin, "remember": false });
        session.post("/login", &body)?
    };
    if !answer.is_done() {
        return Err(messages::own_sign_in_refused(&answer.reason()));
    }
    confirm(&mut session)?;
    session.confirms_with(&secrets.admin);
    Ok(session)
}
