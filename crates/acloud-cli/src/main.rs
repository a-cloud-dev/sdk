use std::path::{Path, PathBuf};
use std::process::ExitCode;

use acloud_cli::build::Bench;
use acloud_cli::project::Project;
use acloud_cli::{Result, add, commands, compat, dev, finished, keys, new, package};
use acloud_cli::{messages, publish, review, schema, surfaces};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "acloud-plugin", version, about = "Write a.cloud plugins")]
struct Arguments {
    /// The plugin folder, the current one if left out
    #[arg(long, global = true)]
    dir: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a new plugin
    New {
        name: String,
        /// The folder of the acloud crate to depend on
        #[arg(long)]
        sdk: Option<PathBuf>,
        /// Begin with documents that have an attached file
        #[arg(long)]
        files: bool,
    },
    /// Compile and describe the plugin
    Build,
    /// Build and verify that nothing is missing or breaks other plugins
    Check {
        /// Write the version that the changes need
        #[arg(long)]
        fix: bool,
        /// Compare with a package or folder instead of released/
        #[arg(long, value_name = "PACKAGE")]
        against: Option<PathBuf>,
    },
    /// Write the migration for changed tables
    Migrate {
        name: Option<String>,
        #[arg(long)]
        allow_data_loss: bool,
    },
    /// Run the tests against PostgreSQL: DATABASE_URL, or one started with Docker
    Test {
        #[arg(last = true)]
        arguments: Vec<String>,
    },
    /// Use the functions of another plugin
    Add {
        plugin: String,
        /// Its folder or description, ../<plugin> if left out
        #[arg(long)]
        from: Option<PathBuf>,
        /// The plugin also works without it
        #[arg(long)]
        optional: bool,
    },
    /// Create the file to publish
    Package,
    /// Sign a package that is already built, with your key
    Sign { package: PathBuf },
    /// Check packages that are already built and print what each may do, as Markdown
    Review {
        #[arg(required = true)]
        packages: Vec<PathBuf>,
        /// The published package of the same plugin, to see what is new
        #[arg(long, value_name = "PACKAGE")]
        before: Vec<PathBuf>,
    },
    /// Show your public key, creating the key pair first if there is none
    Keys,
    /// Run the plugin in an a.cloud on this computer and update it on every change
    Dev {
        /// Use this running a.cloud instead of starting one with Docker
        #[arg(long, env = "ACLOUD_SERVER", conflicts_with_all = ["binary", "fresh"])]
        server: Option<String>,
        /// Start this a.cloud program instead of the Docker image; also ACLOUD_BINARY
        #[arg(long)]
        binary: Option<PathBuf>,
        /// Start with an empty a.cloud
        #[arg(long)]
        fresh: bool,
    },
    /// Add the signed package to a folder that any web server can serve
    Publish {
        #[arg(long)]
        to: PathBuf,
        /// The address under which the folder is served, needed the first time
        #[arg(long)]
        url: Option<String>,
        /// Sign and list this package, built elsewhere, instead of the plugin here
        #[arg(long, value_name = "PACKAGE", conflicts_with_all = ["dir", "url"], requires = "at")]
        package: Option<PathBuf>,
        /// The address the package is already served from
        #[arg(long, value_name = "URL", requires = "package")]
        at: Option<String>,
        /// The published version before it
        #[arg(long, value_name = "PACKAGE", requires = "package")]
        before: Option<PathBuf>,
    },
}

fn create(
    parent: Option<PathBuf>,
    name: &str,
    sdk: Option<PathBuf>,
    with_files: bool,
) -> Result<()> {
    let parent = parent.unwrap_or_else(|| PathBuf::from("."));
    let sdk = sdk.unwrap_or_else(new::default_sdk);
    let root = new::create(&parent, name, &sdk, with_files)?;
    println!(
        "Created {}. Next: cd {name} && acloud-plugin test, or acloud-plugin dev to see it",
        root.display()
    );
    Ok(())
}

fn run(arguments: Arguments) -> Result<()> {
    let directory = arguments.dir;
    let project = || commands::current(directory.as_deref());
    match arguments.command {
        Command::New { name, sdk, files } => {
            return create(directory.clone(), &name, sdk, files);
        }
        Command::Publish {
            to,
            package: Some(file),
            at: Some(at),
            before,
            ..
        } => {
            let before = before.map(|file| finished::read(&file)).transpose()?;
            let now = finished::read(&file)?;
            publish::publish_hosted(&now, before.as_ref(), &to, &at)?;
            println!("Published {} {}", now.manifest.id, now.manifest.version);
        }
        Command::Publish { to, url, .. } => send(&project()?, &to, url.as_deref())?,
        Command::Review { packages, before } => {
            let read = |files: &[PathBuf]| {
                let all = files.iter().map(|file| finished::read(file));
                all.collect::<Result<Vec<_>>>()
            };
            print!("{}", review::text(&read(&packages)?, &read(&before)?)?);
        }
        Command::Keys => show_keys()?,
        Command::Sign { package: file } => {
            let signature = package::sign_finished(&file)?;
            println!("Wrote {}", signature.display());
        }
        Command::Build => {
            let project = project()?;
            commands::build(&project, &mut Bench::quick())?;
            println!("Built {}", project.name);
        }
        Command::Check { fix, against } => check(&project()?, fix, against.as_deref())?,
        Command::Migrate {
            name,
            allow_data_loss,
        } => migrate(&project()?, name.as_deref(), allow_data_loss)?,
        Command::Test { arguments } => commands::test(&project()?, &arguments)?,
        Command::Add {
            plugin,
            from,
            optional,
        } => {
            let add = if optional {
                add::add_optional
            } else {
                add::add
            };
            let added = add(&project()?, &plugin, from.as_deref())?;
            let offered = [added.functions, added.events].concat();
            println!("Added {plugin} {}: {}", added.version, offered.join(", "));
            println!("Wrote in src/lib.rs: {}", added.line);
            println!("Call it like this: {}", added.example);
        }
        Command::Package => {
            let path = commands::package(&project()?)?;
            println!("Wrote {}", path.display());
        }
        Command::Dev {
            server,
            binary,
            fresh,
        } => {
            let program = binary.or_else(|| {
                let named = std::env::var_os("ACLOUD_BINARY").map(PathBuf::from);
                named.filter(|_| server.is_none())
            });
            dev::run(&project()?, server.as_deref(), program.as_deref(), fresh)?;
        }
    }
    Ok(())
}

fn show_keys() -> Result<()> {
    let (signer, is_new) = keys::obtain()?;
    if is_new {
        println!("Created your key pair.");
    }
    println!("Public key: {}", signer.public());
    let path = keys::path()?;
    println!(
        "The private key is in {}. Keep a copy somewhere safe and never share it.",
        path.display()
    );
    Ok(())
}

fn send(project: &Project, to: &Path, url: Option<&str>) -> Result<()> {
    let published = publish::publish(project, to, url)?;
    println!(
        "Published {} {} to {}",
        project.name,
        project.version,
        published.display()
    );
    println!("Serve that folder with any web server. Administrators add its index.json.");
    Ok(())
}

fn migrate(
    project: &acloud_cli::project::Project,
    name: Option<&str>,
    allow_data_loss: bool,
) -> Result<()> {
    match commands::migrate(project, name, allow_data_loss)? {
        Some(written) => println!(
            "Wrote {}. Read it, change it if needed:\n\n{}",
            written.path.display(),
            written.statements
        ),
        None => println!("The tables did not change."),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Arguments::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("error: {failure}");
            ExitCode::FAILURE
        }
    }
}

/// Builds, compares with the release and, with `fix`, writes the versions.
fn check(project: &Project, fix: bool, against: Option<&Path>) -> Result<()> {
    let mut bench = Bench::quick();
    let mut project = commands::current(Some(&project.root))?;
    let mut output = commands::build(&project, &mut bench)?;
    surfaces::check(&project)?;
    let mut report = commands::compare(&project, &output.built, against)?;
    if fix && !report.problems.is_empty() {
        for line in compat::fix::apply(&project, &report.problems)? {
            println!("{line}");
        }
        project = commands::current(Some(&project.root))?;
        output = commands::build(&project, &mut bench)?;
        report = commands::compare(&project, &output.built, against)?;
    }
    compat::require(&report)?;
    commands::require_untold(&project, &output)?;
    for note in report.notes {
        println!("Note: {note}");
    }
    let unmarked = schema::unmarked(&output.built.facts.tables);
    if !unmarked.is_empty() {
        println!("{}", messages::unmarked_people(&unmarked));
    }
    println!("Everything fits.");
    Ok(())
}
