use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use super::install::{self, Kept};
use super::lock::Lock;
use super::session::Session;
use super::shelf::Shelf;
use super::signin;
use super::told::{self, Listening};
use crate::messages::stack as messages;
use crate::stack::secrets::{self, Secrets};
use crate::stack::{Database, Stack, certificate, wait_for};
use crate::{Result, messages as general};

const PORTS_HOST: &str = "PLUGIN_PORTS_HOST";
const PORTS_CERTIFICATE: &str = "PLUGIN_TLS_CERT";
const PORTS_KEY: &str = "PLUGIN_TLS_KEY";

const HERE: &str = "127.0.0.1";

const LEAVE: Duration = Duration::from_secs(3);
const LOOK_AGAIN: Duration = Duration::from_millis(20);

pub enum Choice<'a> {
    Server(&'a str),
    Binary(&'a Path),
    Containers,
}

enum Owned {
    Nothing,
    Program(Child, Database),
    Containers(Stack),
}

impl Drop for Owned {
    fn drop(&mut self) {
        let stopped = match self {
            Self::Nothing => Ok(()),
            Self::Program(child, database) => {
                end(child);
                match database {
                    Database::Container(stack, _) => stack.stop(),
                    _ => Ok(()),
                }
            }
            Self::Containers(stack) => stack.stop(),
        };
        if let Err(failure) = stopped {
            eprintln!("{failure}");
        }
    }
}

pub struct Backend {
    pub session: Session,
    pub shelf: Shelf,
    pub host: String,
    pub kept: Option<Kept>,
    _listening: Option<Listening>,
    owned: Owned,
    secrets: Option<Secrets>,
    _lock: Option<Lock>,
}

impl Backend {
    pub fn stay_signed_in(&mut self) -> Result<()> {
        if signin::is_signed_in(&mut self.session)? {
            return Ok(());
        }
        let server = self.session.server.clone();
        self.session = match &self.secrets {
            Some(secrets) => signin::connect_own(&server, secrets)?,
            None => signin::connect(&server)?,
        };
        Ok(())
    }

    pub fn hides_ports(&self) -> bool {
        matches!(self.owned, Owned::Containers(_))
    }

    pub fn what_stops(&self) -> &'static str {
        match self.owned {
            Owned::Nothing => "The plugin stays as it was last built.",
            _ => "Your a.cloud is stopped; everything in it is kept.",
        }
    }
}

/// Asks first: a server that leaves by itself is not waited for by the next one.
fn end(server: &mut Child) {
    if !matches!(server.try_wait(), Ok(None)) {
        return;
    }
    let asked = Command::new("kill").arg(server.id().to_string()).status();
    let since = Instant::now();
    while asked.as_ref().is_ok_and(ExitStatus::success) && since.elapsed() < LEAVE {
        if !matches!(server.try_wait(), Ok(None)) {
            return;
        }
        std::thread::sleep(LOOK_AGAIN);
    }
    let _ = server.kill();
    let _ = server.wait();
}

fn server_folder(program: &Path) -> Option<PathBuf> {
    program.ancestors().find_map(|folder| {
        let server = folder.join("server");
        server
            .join("resources/views/app.html")
            .is_file()
            .then_some(server)
    })
}

/// Ports stay on this computer, with a certificate of their own. What you set
/// yourself is kept.
fn ports_of_plugins(folder: &Path) -> Result<Vec<(&'static str, OsString)>> {
    let is_set = |name: &str| std::env::var_os(name).is_some();
    let mut found = Vec::new();
    if !is_set(PORTS_HOST) {
        found.push((PORTS_HOST, "127.0.0.1".into()));
    }
    if !is_set(PORTS_CERTIFICATE) && !is_set(PORTS_KEY) {
        let made = certificate::kept(folder)?;
        found.push((PORTS_CERTIFICATE, made.chain.into()));
        found.push((PORTS_KEY, made.key.into()));
    }
    Ok(found)
}

fn launch(program: &Path, database: &str, port: u16, secrets: &Secrets) -> Result<Child> {
    let data = secrets.folder.join("data");
    std::fs::create_dir_all(&data).map_err(|e| general::file(&data, e))?;
    let log = secrets.folder.join("server.log");
    let out = std::fs::File::create(&log).map_err(|e| general::file(&log, e))?;
    let errors = out.try_clone().map_err(|e| general::file(&log, e))?;
    let full = std::path::absolute(program).map_err(|e| general::file(program, e))?;
    let mut command = Command::new(&full);
    command
        .arg("serve")
        .env("DATABASE_URL", database)
        .env("DATA_DIR", &data)
        .env("APP_URL", format!("http://127.0.0.1:{port}"))
        .env("SERVER_HOST", "127.0.0.1")
        .env("SERVER_PORT", port.to_string())
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(errors);
    for (name, value) in ports_of_plugins(&secrets.folder)? {
        command.env(name, value);
    }
    if let Some(folder) = server_folder(&full) {
        command.current_dir(folder);
    }
    command
        .spawn()
        .map_err(|e| general::cannot_run(&program.display().to_string(), e))
}

fn program(path: &Path, plugin: &str, secrets: &Secrets, port: u16) -> Result<Owned> {
    let database = Database::open(plugin, "database", secrets)?;
    let child = launch(path, database.url(), port, secrets)?;
    let mut owned = Owned::Program(child, database);
    if let Owned::Program(child, _) = &mut owned {
        let mut probe = Session::new(&format!("http://127.0.0.1:{port}"), Default::default());
        let log = secrets.folder.join("server.log");
        wait_for("a.cloud", || {
            if child.try_wait().ok().flatten().is_some() {
                return Err(messages::server_program_stopped(&log));
            }
            Ok(probe.get("/up").is_ok_and(|answer| answer.status == 200))
        })?;
    }
    Ok(owned)
}

fn containers(stack: Stack, secrets: &Secrets, port: u16) -> Result<Owned> {
    let image = Stack::image()?;
    let owned = Owned::Containers(stack);
    if let Owned::Containers(stack) = &owned {
        stack.database(secrets)?;
        stack.server(&image, port, secrets)?;
        let mut probe = Session::new(&format!("http://127.0.0.1:{port}"), Default::default());
        wait_for("a.cloud", || {
            stack.server_alive()?;
            Ok(probe.get("/up").is_ok_and(|answer| answer.status == 200))
        })?;
    }
    Ok(owned)
}

fn forget(plugin: &str, with_containers: bool) -> Result<()> {
    if with_containers {
        Stack::new(plugin)?.remove()?;
    }
    let folder = secrets::folder(plugin)?;
    if folder.is_dir() {
        std::fs::remove_dir_all(&folder).map_err(|e| general::file(&folder, e))?;
    }
    Ok(())
}

fn own(choice: &Choice, plugin: &str, key: &str, fresh: bool) -> Result<Backend> {
    let is_program = matches!(choice, Choice::Binary(_));
    if fresh && is_program && std::env::var_os("DATABASE_URL").is_some() {
        return Err(messages::outside_database());
    }
    let lock = Lock::take(plugin)?;
    if fresh {
        let uses_docker = matches!(choice, Choice::Containers) || Stack::new(plugin).is_ok();
        forget(plugin, uses_docker)?;
    }
    let secrets = secrets::load(plugin)?;
    let port = secrets::port(&secrets)?;
    let (owned, bind, host) = if let Choice::Binary(path) = choice {
        let owned = program(path, plugin, &secrets, port)?;
        (owned, HERE.to_owned(), HERE.to_owned())
    } else {
        let stack = Stack::new(plugin)?;
        let reach = stack.reach()?;
        println!("Starting your a.cloud ...");
        (containers(stack, &secrets, port)?, reach.bind, reach.host)
    };
    let address = format!("http://127.0.0.1:{port}");
    let mut session = signin::connect_own(&address, &secrets)?;
    println!("Your a.cloud: {address}");
    println!(
        "Sign in there as `admin` with the password in {}",
        secrets.folder.join("password").display()
    );
    let listening = match &owned {
        Owned::Containers(stack) => told::by(stack.follow_server()?),
        _ => told::in_file(&secrets.folder.join("server.log"))?,
    };
    let kept = install::kept(&mut session, plugin, key, &host)?;
    Ok(Backend {
        shelf: Shelf::open(&bind, kept.as_ref().map(|kept| kept.port))?,
        session,
        host,
        kept,
        _listening: Some(listening),
        owned,
        secrets: Some(secrets),
        _lock: Some(lock),
    })
}

pub fn start(choice: &Choice, plugin: &str, key: &str, fresh: bool) -> Result<Backend> {
    let Choice::Server(given) = choice else {
        return own(choice, plugin, key, fresh);
    };
    let mut session = signin::connect(given)?;
    let kept = install::kept(&mut session, plugin, key, HERE)?;
    Ok(Backend {
        shelf: Shelf::open(HERE, kept.as_ref().map(|kept| kept.port))?,
        session,
        host: HERE.to_owned(),
        kept,
        _listening: None,
        owned: Owned::Nothing,
        secrets: None,
        _lock: None,
    })
}
