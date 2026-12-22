mod common;

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use acloud_cli::dev::session::{Cookies, Session};
use common::{TestResult, Workshop};
use serde_json::{Value, json};

const GREETING: &str = include_str!("guests/greeting.rs");
const SERVER: &str = "http://127.0.0.1:4040";
const SHELF_PORT: u16 = 4041;
const PATIENCE: Duration = Duration::from_secs(600);

struct Stopped(Child);

impl Drop for Stopped {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn environment(name: &str) -> Result<String, std::env::VarError> {
    std::env::var(name)
}

fn server(data: &Path) -> Result<Stopped, Box<dyn std::error::Error>> {
    let child = Command::new(environment("ACLOUD_TEST_SERVER_BINARY")?)
        .arg("serve")
        .env("DATABASE_URL", environment("ACLOUD_TEST_SERVER_DATABASE")?)
        .env("APP_BASE_PATH", environment("ACLOUD_TEST_SERVER_HOME")?)
        .env("DATA_DIR", data)
        .env("APP_URL", SERVER)
        .env("SERVER_HOST", "127.0.0.1")
        .env("SERVER_PORT", "4040")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(Stopped(child))
}

fn signed_in(password: &str) -> Result<Session, Box<dyn std::error::Error>> {
    let mut session = Session::new(SERVER, Cookies::new());
    let started = Instant::now();
    while session.get("/up").is_err() {
        if started.elapsed() > PATIENCE {
            return Err("the server did not start".into());
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    session.get("/login")?;
    let body = json!({ "login": "admin", "password": password, "remember": false });
    let answer = session.post("/login", &body)?;
    assert!(answer.is_done(), "{} {}", answer.status, answer.reason());
    Ok(session)
}

struct Developing {
    process: Stopped,
    lines: Receiver<String>,
}

fn forward(source: impl std::io::Read + Send + 'static, to: std::sync::mpsc::Sender<String>) {
    std::thread::spawn(move || {
        for line in BufReader::new(source).lines().map_while(Result::ok) {
            println!("dev: {line}");
            if to.send(line).is_err() {
                break;
            }
        }
    });
}

impl Developing {
    fn start(workshop: &Workshop, arguments: &[&str]) -> std::io::Result<Self> {
        let mut child = Command::new(env!("CARGO_BIN_EXE_acloud"))
            .args(arguments)
            .current_dir(workshop.root.join("notes"))
            .env("CARGO_TARGET_DIR", workshop.root.join("../plugins"))
            .env("CARGO_BUILD_JOBS", "2")
            .env("ACLOUD_CONFIG_DIR", workshop.config())
            .env("ACLOUD_DEV_PREFIX", "acloud-dev-test-")
            .env("ACLOUD_DEV_PORT", "4040")
            .env(
                "DATABASE_URL",
                std::env::var("ACLOUD_TEST_SERVER_DATABASE").unwrap_or_default(),
            )
            .env(
                "APP_BASE_PATH",
                std::env::var("ACLOUD_TEST_SERVER_HOME").unwrap_or_default(),
            )
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let (sender, lines) = channel();
        if let Some(out) = child.stdout.take() {
            forward(out, sender.clone());
        }
        if let Some(errors) = child.stderr.take() {
            forward(errors, sender);
        }
        Ok(Self {
            process: Stopped(child),
            lines,
        })
    }

    fn until(&self, part: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let mut seen = Vec::new();
        loop {
            let line = self.lines.recv_timeout(PATIENCE)?;
            let is_it = line.contains(part);
            let failed = line.starts_with("error") && part != "keeps running";
            seen.push(line);
            if failed && !is_it {
                return Err(format!("dev failed: {seen:#?}").into());
            }
            if is_it {
                return Ok(seen);
            }
        }
    }

    fn interrupt(mut self) -> TestResult {
        let id = self.process.0.id().to_string();
        Command::new("kill").args(["-INT", &id]).status()?;
        self.until("Stopped.")?;
        assert!(self.process.0.wait()?.success());
        Ok(())
    }
}

fn greet(workshop: &Workshop, word: &str) -> std::io::Result<()> {
    let sdk = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let source = GREETING.replace("SDK", sdk).replace("WORD", word);
    std::fs::write(workshop.root.join("notes/src/lib.rs"), source)
}

fn plugin_without_platform_services(workshop: &Workshop) -> TestResult {
    workshop.plugin("notes", "")?;
    let manifest = workshop.file("notes/Cargo.toml")?;
    let (head, tail) = manifest
        .split_once("[dependencies]")
        .ok_or("no dependencies")?;
    let profile = tail.split_once("[profile.release]").ok_or("no profile")?.1;
    let manifest =
        format!("{head}[dependencies]\nwit-bindgen = \"=0.57.1\"\n\n[profile.release]{profile}");
    std::fs::write(workshop.root.join("notes/Cargo.toml"), manifest)?;
    greet(workshop, "first")?;
    Ok(())
}

fn hello(session: &mut Session, password: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let answer = session.get("/plugins/notes/api/hello")?;
    if answer.status == 401 {
        *session = signed_in(password)?;
    }
    Ok(answer.body)
}

fn reads(
    session: &mut Session,
    password: &str,
    word: &str,
    since: Instant,
) -> Result<Duration, Box<dyn std::error::Error>> {
    while hello(session, password)? != word {
        if since.elapsed() > PATIENCE {
            return Err(format!("{word} never appeared").into());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(since.elapsed())
}

fn visible_after(
    session: &mut Session,
    password: &str,
    workshop: &Workshop,
    word: &str,
) -> Result<Duration, Box<dyn std::error::Error>> {
    let changed = Instant::now();
    greet(workshop, word)?;
    reads(session, password, word, changed)
}

fn served(mut stream: TcpStream, folder: &Path) -> std::io::Result<()> {
    let mut reader = BufReader::new(&stream);
    let mut first = String::new();
    reader.read_line(&mut first)?;
    let mut line = String::new();
    while reader.read_line(&mut line)? > 2 {
        line.clear();
    }
    let path = first.split_whitespace().nth(1).unwrap_or_default();
    let found = std::fs::read(folder.join(path.trim_start_matches('/')));
    let (status, body) = match found {
        Ok(body) => ("200 OK", body),
        Err(_) => ("404 Not Found", Vec::new()),
    };
    let length = body.len();
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
    )?;
    stream.write_all(&body)
}

fn serve(folder: PathBuf) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", SHELF_PORT))?;
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = served(stream, &folder);
        }
    });
    Ok(())
}

fn subscribe(session: &mut Session, public: &str) -> TestResult {
    let body = json!({
        "name": "Published",
        "url": format!("http://127.0.0.1:{SHELF_PORT}/index.json"),
        "publicKeyEd25519": public,
    });
    let added = session.post("/admin/store/registries", &body)?;
    assert_eq!(added.body["pluginCount"], 1, "{}", added.body);
    assert!(added.body["syncError"].is_null(), "{}", added.body);
    let id = added.body["id"].as_str().ok_or("no source id")?.to_owned();
    let trust = format!("/admin/store/registries/{id}/component-trust");
    assert!(session.put(&trust, &json!({ "trusted": true }))?.is_done());
    Ok(())
}

fn install(session: &mut Session, sha256: &str) -> TestResult {
    let mut body = json!({
        "registryId": "published",
        "sha256": sha256,
        "expectedRevision": 0,
        "permissions": [],
        "connections": [],
        "subscriptions": [],
        "turnOn": true,
    });
    let path = "/store/apps/notes/install";
    let offered = session.post(path, &body)?;
    assert_eq!(offered.status, 409, "{}", offered.reason());
    let permissions: Vec<Value> = offered.body["permissions"]
        .as_array()
        .ok_or_else(|| offered.reason())?
        .iter()
        .map(|view| view["permission"].clone())
        .collect();
    body["expectedRevision"] = offered.body["revision"].clone();
    body["permissions"] = Value::Array(permissions);
    let done = session.post(path, &body)?;
    assert!(done.is_done(), "{}", done.reason());
    Ok(())
}

fn a_broken_save_keeps_the_last_version(
    session: &mut Session,
    password: &str,
    workshop: &Workshop,
    developing: &Developing,
    running: &str,
) -> TestResult {
    let source = workshop.root.join("notes/src/lib.rs");
    let text = std::fs::read_to_string(&source)?;
    std::fs::write(&source, format!("{text}\nfn broken() -> u8 {{ \"no\" }}\n"))?;
    let shown = developing.until("keeps running")?;
    assert!(
        shown.iter().any(|line| line.contains("src/lib.rs")),
        "{shown:?}"
    );
    reads(session, password, running, Instant::now())?;
    Ok(())
}

fn publish_and_subscribe(session: &mut Session, password: &str, workshop: &Workshop) -> TestResult {
    greet(workshop, "published")?;
    let address = format!("http://127.0.0.1:{SHELF_PORT}/");
    workshop.succeed("notes", &["publish", "--to", "../shelf", "--url", &address]);
    let shelf = workshop.root.join("shelf");
    serve(shelf.clone())?;
    let index: Value = serde_json::from_slice(&std::fs::read(shelf.join("index.json"))?)?;
    let public = index["public_key_ed25519"].as_str().ok_or("no key")?;
    subscribe(session, public)?;
    let sha256 = index["packages"][0]["sha256"].as_str().ok_or("no digest")?;
    install(session, sha256)?;
    reads(session, password, "published", Instant::now())?;
    Ok(())
}

#[test]
#[ignore = "needs ACLOUD_TEST_SERVER_BINARY, _HOME and an empty _DATABASE"]
fn a_change_shows_in_a_running_server_and_a_folder_can_be_subscribed() -> TestResult {
    let workshop = Workshop::new("server")?;
    plugin_without_platform_services(&workshop)?;
    let program = std::env::var("ACLOUD_TEST_SERVER_BINARY")?;

    let started = Instant::now();
    let developing = Developing::start(&workshop, &["dev", "--binary", &program])?;
    developing.until("Running after")?;
    println!("measured: start to visible {:.1?}", started.elapsed());
    let kept = workshop.config().join("dev/notes");
    let password = std::fs::read_to_string(kept.join("password"))?;
    let mut session = signed_in(&password)?;
    reads(&mut session, &password, "first", Instant::now())?;

    for word in ["second", "third", "fourth"] {
        let took = visible_after(&mut session, &password, &workshop, word)?;
        println!("measured: change to visible {took:.1?}");
        developing.until("Running after")?;
    }
    a_broken_save_keeps_the_last_version(
        &mut session,
        &password,
        &workshop,
        &developing,
        "fourth",
    )?;
    let took = visible_after(&mut session, &password, &workshop, "fixed")?;
    println!("measured: repair to visible {took:.1?}");
    developing.until("Running after")?;
    developing.interrupt()?;
    assert!(session.get("/up").is_err(), "the server still answers");

    let again = Developing::start(&workshop, &["dev", "--binary", &program])?;
    again.until("Running after")?;
    assert_eq!(std::fs::read_to_string(kept.join("password"))?, password);
    again.interrupt()?;
    let _server = server(&kept.join("data"))?;
    let mut session = signed_in(&password)?;
    reads(&mut session, &password, "fixed", Instant::now())?;

    publish_and_subscribe(&mut session, &password, &workshop)?;
    Ok(())
}
