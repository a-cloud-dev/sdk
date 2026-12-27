//! The code that calls another plugin, from what that plugin offers. The macro
//! `acloud::app!` writes it into a plugin, and `acloud-plugin add` reads the
//! same to say what there is to call.

mod events;
mod wrapper;

use std::fmt;

use wit_parser::{InterfaceId, Resolve};

pub use events::{Description, Published, description, valid_name};

/// What another plugin offers, as pinned in `deps/`.
#[derive(Clone, Copy)]
pub struct Offer<'a> {
    pub plugin: &'a str,
    /// The text of `deps/<plugin>.wit`.
    pub wit: Option<&'a str>,
    /// The text of `deps/<plugin>.events.toml`.
    pub events: Option<&'a str>,
    /// The plugin also works without the other one.
    pub is_optional: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    pub arguments: Vec<String>,
}

#[derive(Debug)]
pub struct Client {
    pub version: String,
    pub functions: Vec<Function>,
    /// The constants of its events.
    pub events: Vec<String>,
    /// The items of the module.
    pub code: String,
}

/// What is wrong, with the file and, where one can be named, the line.
#[derive(Debug)]
pub struct Fault(String);

impl fmt::Display for Fault {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.0)
    }
}

impl std::error::Error for Fault {}

/// The number of the first line of `text` that holds `part`.
fn line_of(text: &str, part: &str) -> usize {
    text.lines()
        .position(|line| line.contains(part))
        .map_or(1, |at| at + 1)
}

fn parsed(text: &str, plugin: &str) -> Result<(Resolve, InterfaceId, String), Fault> {
    let file = format!("deps/{plugin}.wit");
    let mut resolve = Resolve::new();
    let package = resolve
        .push_str(&file, text)
        .map_err(|error| Fault(format!("{error:#}")))?;
    let found = &resolve.packages[package];
    let is_wanted = found.name.namespace == "plugin" && found.name.name == plugin;
    let version = found.name.version.as_ref().map(ToString::to_string);
    let interface = found.interfaces.get("api").copied();
    match (is_wanted, interface, version) {
        (true, Some(interface), Some(version)) => Ok((resolve, interface, version)),
        _ => Err(Fault(format!(
            "{file}:{}: this is not what {plugin} offers to other plugins",
            line_of(text, "package ")
        ))),
    }
}

/// Records in the built file that the plugin also works without `plugin`.
fn optional(plugin: &str) -> String {
    let fact = format!(r#"{{"kind":"optional-peer","plugin":"{plugin}"}}"#);
    format!(
        "\nconst _: () = {{\n    #[used]\n    static FACT: &str = {:?};\n}};\n",
        format!("\u{1}acloud-more:{fact}\u{1}")
    )
}

fn calling(plugin: &str, text: &str, client: &mut Client) -> Result<(), Fault> {
    let (resolve, interface, version) = parsed(text, plugin)?;
    let module = wrapper::module(&resolve, interface, plugin, &version).map_err(|unfit| {
        let line = line_of(text, &format!("{unfit}:"));
        Fault(format!(
            "deps/{plugin}.wit:{line}: {unfit} has a form a plugin cannot call"
        ))
    })?;
    client.version = version;
    client.functions = module.functions;
    client.code = module.text;
    Ok(())
}

/// The module that calls another plugin.
pub fn client(offer: &Offer<'_>) -> Result<Client, Fault> {
    let plugin = offer.plugin;
    if offer.wit.is_none() && offer.events.is_none() {
        return Err(Fault(format!(
            "deps/{plugin}.wit is missing. Run: acloud-plugin add {plugin}"
        )));
    }
    let mut client = Client {
        version: String::new(),
        functions: Vec::new(),
        events: Vec::new(),
        code: String::new(),
    };
    if let Some(text) = offer.wit {
        calling(plugin, text, &mut client)?;
        if offer.is_optional {
            client.code.push_str(&optional(plugin));
        }
    }
    if let Some(text) = offer.events {
        let read = description(text, plugin).ok_or_else(|| {
            Fault(format!(
                "deps/{plugin}.events.toml:1: the description of the events of {plugin} cannot be read"
            ))
        })?;
        let declared = wrapper::events(plugin, &read.events);
        client.code.push_str(&declared.text);
        client.events = declared.constants;
        if client.version.is_empty() {
            client.version = read.version;
        }
    }
    Ok(client)
}
