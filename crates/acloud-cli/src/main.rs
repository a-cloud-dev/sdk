use std::path::PathBuf;
use std::process::ExitCode;

use acloud_cli::{Result, add, commands, new};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "acloud", version, about = "Write a.cloud plugins")]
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
    },
    /// Compile and describe the plugin
    Build,
    /// Build and verify that nothing is missing or breaks other plugins
    Check,
    /// Write the migration for changed tables
    Migrate {
        name: Option<String>,
        #[arg(long)]
        allow_data_loss: bool,
    },
    /// Run the tests against a real PostgreSQL from DATABASE_URL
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
    /// Build for a local server (installing is not available yet)
    Dev,
    /// Check for publishing (sending is not available yet)
    Publish,
}

fn create(parent: Option<PathBuf>, name: &str, sdk: Option<PathBuf>) -> Result<()> {
    let parent = parent.unwrap_or_else(|| PathBuf::from("."));
    let sdk = sdk.unwrap_or_else(new::default_sdk);
    let root = new::create(&parent, name, &sdk)?;
    println!("Created {}. Next: cd {name} && acloud test", root.display());
    Ok(())
}

fn run(arguments: Arguments) -> Result<()> {
    let directory = arguments.dir;
    let project = || commands::current(directory.as_deref());
    match arguments.command {
        Command::New { name, sdk } => return create(directory.clone(), &name, sdk),
        Command::Publish => commands::publish(&project()?)?,
        Command::Build => {
            let project = project()?;
            let output = commands::build(&project)?;
            let size = output.built.component.len();
            println!("Built {} ({size} bytes)", project.name);
        }
        Command::Check => {
            commands::check(&project()?)?;
            println!("Everything fits.");
        }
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
            println!(
                "Added {plugin} {}: {}",
                added.version,
                added.functions.join(", ")
            );
        }
        Command::Package => {
            let path = commands::package(&project()?)?;
            println!("Wrote {}", path.display());
        }
        Command::Dev => commands::dev(&project()?)?,
    }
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
