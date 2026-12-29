use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

use wit_component::{ComponentEncoder, DecodedWasm, decode};
use wit_parser::{Resolve, WorldItem, WorldKey};

use crate::facts::{self, Facts};
use crate::project::Project;
use crate::{Result, api, available, events, manifest, messages, origin, page, surfaces, tools};

mod bench;
mod report;

pub use bench::Bench;

const TARGET: &str = "wasm32-unknown-unknown";
pub const MAX_PLUGIN_BYTES: usize = 8 * 1024 * 1024;

const QUICK: &str = "acloud-dev";
const QUICK_SETTINGS: [&str; 5] = [
    "inherits=\"release\"",
    "lto=\"off\"",
    "codegen-units=64",
    "incremental=true",
    "opt-level=2",
];

/// How the plugin is compiled: small and fast to run, or fast to build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Release,
    Quick,
}

impl Profile {
    fn folder(self) -> &'static str {
        match self {
            Profile::Release => "release",
            Profile::Quick => QUICK,
        }
    }

    fn arguments(self) -> Vec<String> {
        let mut arguments = vec!["--profile".to_owned(), self.folder().to_owned()];
        if self == Profile::Quick {
            for setting in QUICK_SETTINGS {
                arguments.push("--config".to_owned());
                arguments.push(format!("profile.{QUICK}.{setting}"));
            }
        }
        arguments
    }
}

/// A plugin that was compiled and inspected.
#[derive(Debug)]
pub struct Built {
    pub component: Vec<u8>,
    pub facts: Facts,
    pub imports: Vec<String>,
    /// Every function it calls, as `interface@version#function`.
    pub calls: BTreeSet<String>,
    /// Newest first.
    pub api: Vec<api::Offered>,
    /// The description of the published events.
    pub events: Option<String>,
    /// The page has surfaces.
    pub draws: bool,
}

fn target_directory(project: &Project) -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| project.root.join("target"), PathBuf::from)
}

fn has_target() -> bool {
    static FOUND: OnceLock<bool> = OnceLock::new();
    *FOUND.get_or_init(|| {
        Command::new("rustc")
            .args(["--print", "target-libdir", "--target", TARGET])
            .output()
            .ok()
            .and_then(|out| String::from_utf8(out.stdout).ok())
            .is_some_and(|path| PathBuf::from(path.trim()).is_dir())
    })
}

fn compiler_settings() -> Option<String> {
    let flag = toml::Value::from(origin::compiler_flag()?);
    Some(format!("target.{TARGET}.rustflags=[{flag}]"))
}

fn compile(project: &Project, profile: Profile, bench: &Bench) -> Result<Vec<u8>> {
    if !has_target() {
        return Err(messages::no_compiler_target());
    }
    let target = target_directory(project);
    let mut cargo = Command::new("cargo");
    cargo
        .args(["build", "--lib", "--target", TARGET])
        .args(profile.arguments())
        .args(compiler_settings().iter().flat_map(|one| ["--config", one]))
        .arg("--target-dir")
        .arg(&target)
        .current_dir(&project.root)
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS");
    bench.cargo(&mut cargo)?;
    let file = format!("{}.wasm", project.name.replace('-', "_"));
    let path = target.join(TARGET).join(profile.folder()).join(file);
    std::fs::read(&path).map_err(|error| messages::file(&path, error))
}

fn componentize(module: &[u8]) -> Result<Vec<u8>> {
    ComponentEncoder::default()
        .validate(true)
        .module(module)
        .and_then(|mut encoder| encoder.encode())
        .map_err(|error| messages::needs_machine_access(&messages::detail(error)))
}

pub(crate) fn decoded(component: &[u8]) -> Result<(Resolve, wit_parser::WorldId)> {
    match decode(component) {
        Ok(DecodedWasm::Component(resolve, world)) => Ok((resolve, world)),
        Ok(DecodedWasm::WitPackage(..)) => Err(messages::unreadable_build("not a built plugin")),
        Err(error) => Err(messages::unreadable_build(error)),
    }
}

fn interface_names<'a>(
    resolve: &Resolve,
    items: impl Iterator<Item = (&'a WorldKey, &'a WorldItem)>,
) -> Vec<String> {
    let mut names: Vec<String> = items
        .filter_map(|(_, item)| match item {
            WorldItem::Interface { id, .. } => resolve.id_of(*id),
            _ => None,
        })
        .collect();
    names.sort();
    names
}

/// The interfaces a built plugin needs.
pub fn imports(component: &[u8]) -> Result<Vec<String>> {
    let (resolve, world) = decoded(component)?;
    let world = &resolve.worlds[world];
    Ok(interface_names(&resolve, world.imports.iter()))
}

/// The interfaces a built plugin offers.
pub fn exports(component: &[u8]) -> Result<Vec<String>> {
    let (resolve, world) = decoded(component)?;
    let exports = resolve.worlds[world].exports.iter();
    Ok(interface_names(&resolve, exports))
}

/// The functions of other interfaces a built plugin calls.
fn calls(component: &[u8]) -> Result<BTreeSet<String>> {
    let (resolve, world) = decoded(component)?;
    let mut names = BTreeSet::new();
    for item in resolve.worlds[world].imports.values() {
        if let WorldItem::Interface { id, .. } = item
            && let Some(interface) = resolve.id_of(*id)
        {
            let functions = resolve.interfaces[*id].functions.keys();
            names.extend(functions.map(|function| format!("{interface}#{function}")));
        }
    }
    Ok(names)
}

fn answers_requests(component: &[u8]) -> Result<bool> {
    Ok(exports(component)?
        .iter()
        .any(|name| name.starts_with("acloud:http/handler@")))
}

struct Compiled {
    module: Vec<u8>,
    component: Vec<u8>,
}

/// Quick code is larger. Whether the plugin fits is judged by the code that is
/// handed out, which is compiled as soon as the quick code is over the limit.
fn compiled_to_fit(project: &Project, bench: &Bench) -> Result<Compiled> {
    let mut size = 0;
    let profiles: &[Profile] = match bench.profile {
        Profile::Quick => &[Profile::Quick, Profile::Release],
        Profile::Release => &[Profile::Release],
    };
    for profile in profiles {
        let module = compile(project, *profile, bench)?;
        let component = componentize(&module)?;
        size = component.len();
        if size <= MAX_PLUGIN_BYTES {
            return Ok(Compiled { module, component });
        }
    }
    Err(messages::too_large(size, MAX_PLUGIN_BYTES))
}

fn inspect(project: &Project, compiled: Compiled) -> Result<Built> {
    let Compiled { module, component } = compiled;
    let facts = facts::read(&module)?;
    if !facts.routes.is_empty() && !answers_requests(&component)? {
        return Err(messages::routes_unreachable());
    }
    let imports = imports(&component)?;
    manifest::require_known_calls(project, &imports)?;
    available::require(&imports)?;
    events::require_known(project, &facts)?;
    let api = api::offered(&component, &project.name)?;
    let events = events::describe(project, &facts)?;
    let calls = calls(&component)?;
    Ok(Built {
        component,
        facts,
        imports,
        calls,
        api,
        events,
        draws: false,
    })
}

/// Compiles the plugin and reads what it needs. A plugin with a `page` folder also
/// gets `page/generated.ts` and the bundled page in `target/acloud`.
pub fn compiled(project: &Project, bench: &mut Bench) -> Result<Built> {
    page::begin(project, &mut bench.page)?;
    let built = inspect(project, compiled_to_fit(project, bench)?)?;
    page::finish(project, &built.facts, &mut bench.page)?;
    tools::write(project, &built.facts)?;
    let draws = surfaces::are_drawn(project)?;
    Ok(Built { draws, ..built })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publishing_compiles_the_release_profile_as_the_plugin_wrote_it() {
        assert_eq!(Profile::Release.arguments(), ["--profile", "release"]);
    }

    #[test]
    fn developing_compiles_incrementally_without_link_time_optimisation() {
        let arguments = Profile::Quick.arguments();

        assert_eq!(arguments[..2], ["--profile", "acloud-dev"]);
        for setting in ["inherits=\"release\"", "lto=\"off\"", "incremental=true"] {
            assert!(arguments.contains(&format!("profile.acloud-dev.{setting}")));
        }
    }
}
