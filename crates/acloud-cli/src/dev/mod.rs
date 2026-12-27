mod backend;
mod cycle;
mod install;
mod patience;
pub mod session;
mod shelf;
mod signin;
mod watch;

use std::path::Path;
use std::time::{Duration, Instant};

use crate::build::Bench;
use crate::keys::{self, Signer};
use crate::project::Project;
use crate::{Failure, Result, stop};

use backend::Backend;
pub use backend::Choice;
use install::Source;

const PAUSE: Duration = Duration::from_millis(50);

struct Running {
    project: Project,
    bench: Bench,
    signer: Signer,
    backend: Backend,
    source: Option<Source>,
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
    fn publish(&mut self, plugin: &str, digest: &str) -> Result<()> {
        let source = match self.source.take() {
            Some(source) => source,
            None => {
                let url = format!("{}/index.json", self.backend.address_of_shelf);
                let key = self.signer.public();
                install::register(&mut self.backend.session, plugin, &url, &key)?
            }
        };
        let installed = source.install(&mut self.backend.session, plugin, digest);
        self.source = Some(source);
        installed
    }

    fn update(&mut self, since: Instant) -> Result<()> {
        self.project = Project::open(&self.project.root)?;
        let base = &self.backend.address_of_shelf;
        let candidate = cycle::candidate(&self.project, &mut self.bench, &self.signer, base)?;
        if candidate.fingerprint == self.fingerprint {
            println!("Nothing changed in what the plugin does.");
            return Ok(());
        }
        self.backend.stay_signed_in()?;
        self.backend.shelf.replace(candidate.files);
        let plugin = self.project.name.clone();
        self.publish(&plugin, &candidate.digest)?;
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

    fn attempt(&mut self, since: Instant) {
        let outcome = patience::until_it_answers(
            || self.update(since),
            |pause| {
                let seconds = pause.as_secs();
                eprintln!("Your a.cloud is busy, trying again in {seconds} s ...");
                std::thread::sleep(pause);
                !stop::requested()
            },
        );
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

    fn withdraw(&mut self) -> Result<()> {
        let Some(source) = self.source.take() else {
            return Ok(());
        };
        self.backend.shelf.replace(cycle::nothing(&self.signer)?);
        self.backend.stay_signed_in()?;
        source.withdraw(&mut self.backend.session)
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

fn start(project: &Project, choice: &Choice, fresh: bool) -> Result<Running> {
    let (signer, is_new) = keys::obtain()?;
    if is_new {
        println!(
            "Created your signing key in {}. Keep a copy of it.",
            keys::path()?.display()
        );
    }
    Ok(Running {
        project: project.clone(),
        bench: Bench::developing(),
        signer,
        backend: backend::start(choice, &project.name, fresh)?,
        source: None,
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
