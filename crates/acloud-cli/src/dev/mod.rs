mod backend;
mod cycle;
mod install;
mod lock;
mod patience;
pub mod session;
mod shelf;
mod signin;
mod told;
mod watch;

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::build::Bench;
use crate::keys::{self, Signer};
use crate::messages::stack::interrupted;
use crate::project::Project;
use crate::{Failure, Result, stop};

use backend::Backend;
pub use backend::Choice;
use cycle::Candidate;
use install::Source;

const PAUSE: Duration = Duration::from_millis(50);

struct Running {
    project: Project,
    bench: Arc<Mutex<Bench>>,
    signer: Arc<Signer>,
    backend: Backend,
    source: Source,
    fingerprint: String,
}

/// What to open to see the plugin: its page, or else its routes.
fn address(server: &str, project: &Project) -> String {
    let plugin = &project.name;
    if project.root.join("page").is_dir() {
        format!("{server}/apps/{plugin}")
    } else {
        format!("{server}/plugins/{plugin}/api")
    }
}

impl Running {
    fn update(&mut self, since: Instant) -> Result<()> {
        self.project = Project::open(&self.project.root)?;
        let base = format!("http://{}:{}", self.backend.host, self.backend.shelf.port);
        let candidate = self.candidate(base)?;
        if candidate.fingerprint == self.fingerprint {
            println!("Nothing changed in what the plugin does.");
            return Ok(());
        }
        self.backend.stay_signed_in()?;
        self.backend.shelf.replace(candidate.files);
        let session = &mut self.backend.session;
        self.source
            .install(session, &self.project.name, &candidate.digest)?;
        self.fingerprint = candidate.fingerprint;
        if candidate.has_ports && self.backend.hides_ports() {
            println!("The ports of your plugin open only with --binary.");
        }
        println!(
            "Running after {:.1} s: {}",
            since.elapsed().as_secs_f32(),
            address(&self.backend.session.server, &self.project)
        );
        Ok(())
    }

    /// Builds beside, so that Ctrl-C does not have to wait for the build.
    fn candidate(&self, base: String) -> Result<Candidate> {
        let project = self.project.clone();
        let (bench, signer) = (Arc::clone(&self.bench), Arc::clone(&self.signer));
        let building = move || {
            let mut bench = bench.lock().unwrap_or_else(PoisonError::into_inner);
            cycle::candidate(&project, &mut bench, &signer, &base)
        };
        stop::beside(building, stop::requested).ok_or_else(interrupted)?
    }

    fn attempt(&mut self, since: Instant) {
        let outcome = patience::until_it_answers(|| self.update(since), wait);
        if let Err(failure) = outcome
            && !stop::requested()
        {
            let shown = failure.to_string();
            let lead = if shown.starts_with("error") {
                ""
            } else {
                "error: "
            };
            eprintln!("\n{lead}{shown}");
            eprintln!("The last working version keeps running.\n");
        }
    }

    /// A server that is still at work ends or finishes that by itself. Asking it
    /// for more would only make you wait.
    fn withdraw(&mut self) -> Result<()> {
        if self.backend.session.was_left() {
            return Ok(());
        }
        self.backend.session.hurry();
        self.backend.shelf.replace(cycle::nothing(&self.signer)?);
        self.backend.stay_signed_in()?;
        self.source.withdraw(&mut self.backend.session)
    }

    fn watch(&mut self) {
        let root = self.project.root.clone();
        let mut seen = watch::snapshot(&root);
        println!("Building. The first time takes a minute, a change only seconds.");
        self.attempt(Instant::now());
        while !stop::requested() {
            std::thread::sleep(PAUSE);
            if watch::snapshot(&root) != seen {
                let since = Instant::now();
                seen = watch::settled(&root);
                self.attempt(since);
            }
        }
    }
}

fn wait(pause: Duration) -> bool {
    let seconds = pause.as_secs();
    eprintln!("Your a.cloud is busy, trying again in {seconds} s ...");
    !stop::within(pause)
}

/// The source is there before the first build, so what the server refuses for
/// good ends the command instead of coming back with every save.
fn registered(backend: &mut Backend, plugin: &str, signer: &Signer) -> Result<Source> {
    backend.shelf.replace(cycle::nothing(signer)?);
    let url = install::address(&backend.host, backend.shelf.port);
    let kept = backend.kept.as_ref().map(|kept| kept.id.as_str());
    let key = signer.public();
    let session = &mut backend.session;
    patience::until_it_answers(
        || install::register(session, plugin, (kept, &url), &key),
        wait,
    )
}

fn start(project: &Project, choice: &Choice, fresh: bool) -> Result<Running> {
    let (signer, is_new) = keys::obtain()?;
    if is_new {
        println!(
            "Created your signing key in {}. Keep a copy of it.",
            keys::path()?.display()
        );
    }
    let mut backend = backend::start(choice, &project.name, &signer.public(), fresh)?;
    let source = registered(&mut backend, &project.name, &signer)?;
    Ok(Running {
        project: project.clone(),
        bench: Arc::new(Mutex::new(Bench::developing())),
        signer: Arc::new(signer),
        backend,
        source,
        fingerprint: String::new(),
    })
}

fn choice<'a>(server: Option<&'a str>, binary: Option<&'a Path>) -> Choice<'a> {
    match (server, binary) {
        (Some(address), _) => Choice::Server(address),
        (None, Some(program)) => Choice::Binary(program),
        (None, None) => Choice::Containers,
    }
}

pub fn run(
    project: &Project,
    server: Option<&str>,
    binary: Option<&Path>,
    fresh: bool,
) -> Result<()> {
    let choice = choice(server, binary);
    let asks = matches!(choice, Choice::Server(_));
    if !asks {
        stop::listen()?;
    }
    let mut running = start(project, &choice, fresh)?;
    if asks {
        stop::listen()?;
    }
    println!("Watching {}. Stop with Ctrl-C.", project.root.display());
    running.watch();
    if let Err(Failure { problem, .. }) = running.withdraw() {
        eprintln!("{problem}");
    }
    println!("Stopped. {}", running.backend.what_stops());
    Ok(())
}
