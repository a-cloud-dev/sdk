//! Every message the command shows. Plain words, and the command that helps.

pub mod compat;
pub mod declared;
pub mod dev;
pub mod events;
pub mod finish;
pub mod stack;
pub mod surfaces;

use std::fmt::Display;
use std::path::Path;

use crate::Failure;

pub fn not_a_plugin(directory: &Path) -> Failure {
    Failure::with_fix(
        format!("{} holds no plugin", directory.display()),
        "Run this inside a plugin folder, or create one with: acloud-plugin new <name>",
    )
}

pub fn file(path: &Path, problem: impl Display) -> Failure {
    Failure::new(format!("{}: {problem}", path.display()))
}

pub fn bad_name(name: &str) -> Failure {
    Failure::with_fix(
        format!("`{name}` cannot name a plugin"),
        "Use a-z, 0-9 and -, start with a letter, for example: acloud-plugin new my-notes",
    )
}

pub fn missing_field(field: &str) -> Failure {
    Failure::with_fix(
        format!("Cargo.toml has no {field} under [package]"),
        "Add name and version there.",
    )
}

pub fn bad_version(version: &str) -> Failure {
    Failure::with_fix(
        format!("`{version}` is not a version"),
        "Write it like 1.0.0 in Cargo.toml.",
    )
}

pub fn already_exists(path: &Path) -> Failure {
    Failure::with_fix(
        format!("{} already exists", path.display()),
        "Choose another name or remove it first.",
    )
}

pub fn compile_failed() -> Failure {
    Failure::with_fix(
        "the plugin does not compile; the compiler showed the lines above",
        "Fix them and run: acloud-plugin build",
    )
}

pub fn not_offered_yet(what: &str) -> Failure {
    Failure::with_fix(
        format!("a.cloud does not offer {what} yet, so this plugin could not be installed"),
        "Remove it for now; the guide lists what a plugin can use today.",
    )
}

pub fn no_compiler_target() -> Failure {
    Failure::with_fix(
        "the Rust target for plugins is missing",
        "Run: rustup target add wasm32-unknown-unknown",
    )
}

pub fn cannot_run(program: &str, problem: impl Display) -> Failure {
    Failure::new(format!("cannot run {program}: {problem}"))
}

pub fn needs_machine_access(detail: &str) -> Failure {
    Failure::with_fix(
        format!("a dependency needs something plugins do not get{detail}"),
        "Remove the dependency that reads files, the clock, random numbers or the network.",
    )
}

pub fn unreadable_build(problem: impl Display) -> Failure {
    Failure::with_fix(
        format!("the built plugin cannot be read{}", detail(problem)),
        "Run: acloud-plugin build",
    )
}

pub fn routes_unreachable() -> Failure {
    Failure::with_fix(
        "the routes of this plugin cannot be reached",
        "Check that Cargo.toml has crate-type = [\"cdylib\", \"rlib\"] under [lib].",
    )
}

/// Technical details, only shown when ACLOUD_DEBUG is set.
pub fn detail(problem: impl Display) -> String {
    match std::env::var_os("ACLOUD_DEBUG") {
        Some(_) => format!(": {problem:#}"),
        None => String::new(),
    }
}

pub fn too_large(bytes: usize, limit: usize) -> Failure {
    Failure::with_fix(
        format!("the plugin is {bytes} bytes, the server takes at most {limit}"),
        "Remove large dependencies.",
    )
}

pub fn package_too_large(bytes: usize, limit: usize) -> Failure {
    Failure::with_fix(
        format!("the package is {bytes} bytes, the server takes at most {limit}"),
        "Use a shorter video or smaller pictures.",
    )
}

pub fn unknown_call_target(interface: &str, plugin: &str) -> Failure {
    Failure::with_fix(
        format!("the plugin calls {interface}, which was not added"),
        format!("Run: acloud-plugin add {plugin}"),
    )
}

pub fn twice_the_same_route(method: &str, path: &str) -> Failure {
    Failure::with_fix(
        format!("two functions answer {} {path}", method.to_uppercase()),
        "Give one of them another path.",
    )
}

pub fn twice_the_same_port(port: u16) -> Failure {
    Failure::with_fix(
        format!("two functions have the port {port}"),
        "Give one of them another number in #[port(...)].",
    )
}

pub fn twice_the_same(what: &str, name: &str) -> Failure {
    Failure::new(format!("two {what} are called {name}: rename one of them"))
}

pub fn opening_needs_a_page_and_files() -> Failure {
    Failure::new("[[opens]] needs a page and code that reads files with acloud::files")
}

pub fn bad_opens() -> Failure {
    Failure::with_fix(
        "an [[opens]] in plugin.toml is not right",
        "It names up to 32 extensions like \"docx\", types like \"text/plain\" \
         and a path inside your page with {file}, like \"/open/{file}\". 8 at most.",
    )
}

pub fn reading_needs_files() -> Failure {
    Failure::new("[[reads_all]] needs code that reads files with acloud::files")
}

pub fn bad_reads_all() -> Failure {
    Failure::with_fix(
        "a [[reads_all]] in plugin.toml is not right",
        "It names up to 16 kinds like \"application/pdf\", \"image/*\", \"video/*\" or \
         \"audio/*\", each once, and why in English.",
    )
}

pub fn bad_creates() -> Failure {
    Failure::with_fix(
        "a [[creates]] in plugin.toml is not right",
        "It names an extension your app opens, names with `en` and a template: \
         a file in assets/ of at most 1 MiB, such as blank.docx. 8 at most.",
    )
}

pub fn beginning_needs_a_page() -> Failure {
    Failure::new("[[begins]] needs a page, on which the form stands")
}

pub fn too_many_begins() -> Failure {
    Failure::new("plugin.toml has 8 [[begins]] at most, each with another `what`")
}

pub fn bad_begins(what: &str) -> Failure {
    Failure::with_fix(
        format!("the [[begins]] `{what}` in plugin.toml is not right"),
        "It has a `what` like \"event\" or your own like \"cases:case\", an icon of the kit, \
         a path of your page, `names` with `en`, and up to 12 fields in `takes`, such as \
         title = \"line\". See guide/beginning.md.",
    )
}

pub fn begun_files_need_files() -> Failure {
    Failure::with_fix(
        "a [[begins]] takes files, but no code opens them",
        "Open them with acloud::files, or say files = \"copies\" to get copies as uploads.",
    )
}

pub fn too_many_tools(most: usize) -> Failure {
    Failure::new(format!("a plugin has {most} tools at most"))
}

pub fn tool_takes_too_much(tool: &str) -> Failure {
    Failure::new(format!(
        "the input of the tool {tool} is too large: take fewer values"
    ))
}

pub fn twice_the_same_table(name: &str) -> Failure {
    Failure::with_fix(
        format!("two structs are stored as the table {name}"),
        "Rename one with #[table(name = \"...\")].",
    )
}

pub fn unknown_reference(table: &str, column: &str, target: &str) -> Failure {
    Failure::with_fix(
        format!("{table}.{column} refers to {target}, which is not a table of this plugin"),
        "Name a struct with #[derive(Table)] in #[references(...)].",
    )
}

pub fn schema_changed() -> Failure {
    Failure::with_fix(
        "the tables changed since the last migration",
        "Run: acloud-plugin migrate",
    )
}

pub fn data_would_be_lost(changes: &[String]) -> Failure {
    Failure::with_fix(
        format!("this change can lose data:\n  {}", changes.join("\n  ")),
        "If that is intended, run: acloud-plugin migrate --allow-data-loss\n\
         To rename instead, edit the new migration to use RENAME COLUMN.",
    )
}

pub fn type_changed(table: &str, column: &str) -> Failure {
    Failure::with_fix(
        format!("the type of {table}.{column} changed, which cannot be done in place"),
        "Add a field with a new name, copy the values, and remove the old one later.\n\
         Then run: acloud-plugin migrate",
    )
}

pub fn circular_tables(names: &[String]) -> Failure {
    Failure::with_fix(
        format!("these tables refer to each other: {}", names.join(", ")),
        "Remove one of the #[references(...)] marks.",
    )
}

pub fn migration_number_twice(first: &str, second: &str) -> Failure {
    Failure::with_fix(
        format!("two migrations have the same number: {first} and {second}"),
        "Give the newer one the next free number. A published migration keeps its own.",
    )
}

pub fn bad_migration_name(name: &str) -> Failure {
    Failure::with_fix(
        format!("`{name}` cannot name a migration"),
        "Use a-z, 0-9, _ and -, for example: acloud-plugin migrate add_due_date",
    )
}

pub fn plugin_not_found(name: &str, tried: &Path) -> Failure {
    Failure::with_fix(
        format!("nothing to add for {name} in {}", tried.display()),
        format!("Build that plugin, then run: acloud-plugin add {name} --from <its folder>"),
    )
}

pub fn offers_nothing(name: &str) -> Failure {
    Failure::with_fix(
        format!("{name} offers no functions and no events to other plugins"),
        "Its author adds them with #[acloud::export] or #[acloud::event], then runs: acloud-plugin build",
    )
}

pub fn file_in_the_way(path: &Path) -> Failure {
    Failure::with_fix(
        format!("{} was not written by acloud-plugin add", path.display()),
        "Rename your module, then run the command again.",
    )
}

pub fn manifest_differs(what: &str) -> Failure {
    Failure::with_fix(
        format!("the manifest does not match the built plugin: {what}"),
        "Do not edit the files in target/acloud. Run: acloud-plugin build",
    )
}

pub fn tests_failed() -> Failure {
    Failure::with_fix(
        "tests failed; see above",
        "Fix them and run: acloud-plugin test",
    )
}

pub fn not_available_yet(what: &str, instead: &str) -> Failure {
    Failure::with_fix(format!("not available yet: {what}"), instead)
}

pub fn listing_missing() -> Failure {
    Failure::with_fix(
        "listing.toml is missing; it holds the texts and pictures the catalog shows",
        "Copy the one of a new plugin: acloud-plugin new example",
    )
}

pub fn listing_unreadable(problem: &str) -> Failure {
    Failure::with_fix(
        format!("listing.toml cannot be read: {problem}"),
        "Compare it with the one of a new plugin.",
    )
}

pub fn listing_text_missing(field: &str) -> Failure {
    Failure::with_fix(
        format!("listing.toml has no text for {field}"),
        "Every language under [names] needs all texts. Add it to listing.toml.",
    )
}

pub fn listing_text_too_long(field: &str, limit: usize) -> Failure {
    Failure::with_fix(
        format!("listing.toml: {field} is longer than {limit} characters"),
        "Shorten it.",
    )
}

pub fn listing_language(code: &str) -> Failure {
    Failure::with_fix(
        format!("listing.toml: `{code}` is not a language code"),
        "Use two small letters, for example en or de.",
    )
}

pub fn listing_category(name: &str) -> Failure {
    Failure::with_fix(
        format!("listing.toml: `{name}` cannot be a category"),
        "Use one word of small letters, for example category = \"productivity\".",
    )
}

pub fn changelog_missing(version: &str) -> Failure {
    Failure::with_fix(
        format!("listing.toml does not say what is new in version {version}"),
        format!("Add a [[changelog]] with version = \"{version}\"."),
    )
}

pub fn changelog_date(version: &str) -> Failure {
    Failure::with_fix(
        format!("listing.toml: the changelog of {version} has no proper date"),
        "Write it like date = \"2026-01-31\".",
    )
}

pub fn too_many_screenshots(limit: usize) -> Failure {
    Failure::with_fix(
        format!("listing.toml lists more than {limit} screenshots"),
        "Remove some [[screenshots]].",
    )
}

pub fn file_outside_assets(file: &str) -> Failure {
    Failure::with_fix(
        format!("{file} is not a file in the assets folder of the plugin"),
        "Put it there and name it like assets/overview.png, without spaces.",
    )
}

pub fn listed_file_missing(file: &str) -> Failure {
    Failure::with_fix(
        format!("{file} is named in listing.toml but does not exist"),
        "Add the file or remove its line.",
    )
}

pub fn listed_file_too_large(file: &str, limit: u64) -> Failure {
    Failure::with_fix(
        format!("{file} is larger than {limit} KiB"),
        "Make it smaller or compress it.",
    )
}

pub fn wrong_file_type(file: &str, wanted: &str) -> Failure {
    Failure::with_fix(
        format!("{file} has a type that cannot be shown here"),
        format!("Save it as {wanted}."),
    )
}

pub fn broken_file(file: &str) -> Failure {
    Failure::with_fix(
        format!("{file} is damaged or is not what its name says"),
        "Export it again from your drawing or recording program.",
    )
}

pub fn wrong_dimensions(file: &str, width: usize, height: usize, rule: &str) -> Failure {
    Failure::with_fix(
        format!("{file} is {width}x{height}"),
        format!("Make it {rule}."),
    )
}

pub fn icon_not_square(file: &str) -> Failure {
    Failure::with_fix(
        format!("{file} is not square"),
        "Give it a square viewBox, for example viewBox=\"0 0 64 64\".",
    )
}

pub fn picture_not_self_contained(file: &str) -> Failure {
    Failure::with_fix(
        format!("{file} runs a script or loads something from elsewhere"),
        "Keep only shapes and text in the file.",
    )
}

pub fn migration_refused(path: &Path, reason: &str) -> Failure {
    Failure::with_fix(
        format!("the server would not run {}: {reason}", path.display()),
        "Change that statement. Published migrations cannot be changed: add a new one.",
    )
}

pub fn unmarked_people(columns: &[String]) -> String {
    format!(
        "Warning: {} may hold a person and does not say what becomes of the row when they \
         are gone for good. Mark the field with #[person(goes)] or #[person(stays)].",
        columns.join(", ")
    )
}
