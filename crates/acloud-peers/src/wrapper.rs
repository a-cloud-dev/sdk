use heck::{ToSnakeCase, ToUpperCamelCase};
use wit_parser::{Function, InterfaceId, Resolve, Type, TypeDefKind, TypeId};

use crate::events::Published;

/// The name of the function or type that cannot cross.
type Unfit = String;

pub(crate) struct Module {
    pub(crate) text: String,
    pub(crate) functions: Vec<crate::Function>,
}

pub(crate) struct Events {
    pub(crate) text: String,
    pub(crate) constants: Vec<String>,
}

const KEYWORDS: [&str; 39] = [
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "static", "struct", "type",
];

fn rust_name(name: &str) -> String {
    let snake = name.to_snake_case();
    if KEYWORDS.contains(&snake.as_str()) {
        format!("{snake}_")
    } else {
        snake
    }
}

struct Types<'a> {
    resolve: &'a Resolve,
    plugin: &'a str,
}

impl Types<'_> {
    fn unsupported(&self) -> Unfit {
        String::new()
    }

    fn definition(&self, id: TypeId) -> (&Option<String>, &TypeDefKind) {
        let found = &self.resolve.types[id];
        (&found.name, &found.kind)
    }

    fn holds_text(&self, ty: Type) -> bool {
        match ty {
            Type::String => true,
            Type::Id(id) => match self.definition(id).1 {
                TypeDefKind::List(_) => true,
                TypeDefKind::Type(inner) | TypeDefKind::Option(inner) => self.holds_text(*inner),
                TypeDefKind::Record(found) => found.fields.iter().any(|f| self.holds_text(f.ty)),
                _ => false,
            },
            _ => false,
        }
    }

    fn primitive(&self, ty: Type) -> Option<&'static str> {
        Some(match ty {
            Type::Bool => "bool",
            Type::U8 => "u8",
            Type::S32 => "i32",
            Type::U32 => "u32",
            Type::S64 => "i64",
            Type::U64 => "u64",
            Type::F64 => "f64",
            _ => return None,
        })
    }

    fn owned(&self, ty: Type) -> Result<String, Unfit> {
        if let Some(name) = self.primitive(ty) {
            return Ok(name.to_owned());
        }
        let Type::Id(id) = ty else {
            return match ty {
                Type::String => Ok("String".to_owned()),
                _ => Err(self.unsupported()),
            };
        };
        let (name, kind) = self.definition(id);
        match (name, kind) {
            (_, TypeDefKind::Type(inner)) => self.owned(*inner),
            (_, TypeDefKind::List(inner)) => Ok(format!("Vec<{}>", self.owned(*inner)?)),
            (_, TypeDefKind::Option(inner)) => Ok(format!("Option<{}>", self.owned(*inner)?)),
            (Some(name), TypeDefKind::Record(_) | TypeDefKind::Enum(_)) => {
                Ok(name.to_upper_camel_case())
            }
            _ => Err(self.unsupported()),
        }
    }

    /// The form a parameter takes in the generated bindings.
    fn passed(&self, ty: Type) -> Result<String, Unfit> {
        if let Some(name) = self.primitive(ty) {
            return Ok(name.to_owned());
        }
        let Type::Id(id) = ty else {
            return match ty {
                Type::String => Ok("&str".to_owned()),
                _ => Err(self.unsupported()),
            };
        };
        match self.definition(id).1 {
            TypeDefKind::Type(inner) => self.passed(*inner),
            TypeDefKind::List(inner) => Ok(format!("&[{}]", self.owned(*inner)?)),
            TypeDefKind::Option(inner) => Ok(format!("Option<{}>", self.passed(*inner)?)),
            TypeDefKind::Record(_) if self.holds_text(ty) => Ok(format!("&{}", self.owned(ty)?)),
            _ => self.owned(ty),
        }
    }

    fn result(&self, function: &Function) -> Result<String, Unfit> {
        let Some(Type::Id(id)) = function.result else {
            return Err(self.unsupported());
        };
        let TypeDefKind::Result(found) = self.definition(id).1 else {
            return Err(self.unsupported());
        };
        let is_known = matches!(found.err, Some(Type::Id(error))
            if self.definition(error).0.as_deref() == Some("failure"));
        if !is_known {
            return Err(self.unsupported());
        }
        found
            .ok
            .map_or_else(|| Ok("()".to_owned()), |ty| self.owned(ty))
    }
}

/// The argument as a value of its own, to hand to a stand-in of a test.
fn owned_copy(argument: &str, passed: &str) -> String {
    let convert = match passed {
        "Option<&str>" => ".map(str::to_owned)",
        _ if passed.starts_with("Option<&[") => ".map(<[_]>::to_vec)",
        _ if passed.starts_with("Option<&") => ".cloned()",
        _ if passed.starts_with("&[") => ".to_vec()",
        _ => ".to_owned()",
    };
    format!("{argument}{convert}, ")
}

/// What the function takes, what it prepares and what it sends for one argument.
fn taken(argument: &str, passed: String) -> (String, String, String) {
    match passed.as_str() {
        "i64" => (
            "impl Into<i64>".to_owned(),
            format!("    let {argument}: i64 = {argument}.into();\n"),
            argument.to_owned(),
        ),
        "&[i64]" => (
            "impl IntoIterator<Item = impl Into<i64>>".to_owned(),
            format!(
                "    let {argument}: Vec<i64> = \
                 {argument}.into_iter().map(Into::into).collect();\n"
            ),
            format!("&{argument}"),
        ),
        _ => (passed, String::new(), argument.to_owned()),
    }
}

fn function(types: &Types, module: &str, found: &Function) -> Result<String, Unfit> {
    let name = rust_name(&found.name);
    let mut parameters = Vec::new();
    let mut arguments = Vec::new();
    let mut copies = String::new();
    let mut kept = String::new();
    for parameter in &found.params {
        let argument = rust_name(&parameter.name);
        let passed = types.passed(parameter.ty)?;
        copies.push_str(&owned_copy(&argument, &passed));
        let (taken, prepare, sent) = taken(&argument, passed);
        kept.push_str(&prepare);
        parameters.push(format!("{argument}: {taken}"));
        arguments.push(sent);
    }
    let plugin = types.plugin;
    let result = types.result(found)?;
    let parameters = parameters.join(", ");
    let arguments = arguments.join(", ");
    Ok(format!(
        "#[track_caller]\npub fn {name}({parameters}) -> acloud::Result<{result}> {{\n{kept}    \
         let stand_in = acloud::peer::stand_in(\"{plugin}::{name}\", || ({copies}));\n    \
         if let Some(answer) = stand_in {{\n        return answer;\n    }}\n    \
         acloud::peer::call(\"{plugin}::{name}\", || {{\n        \
         raw::plugin::{module}::api::{name}({arguments}).map_err(failed)\n    }})\n}}\n"
    ))
}

fn shared_types(types: &Types, interface: InterfaceId) -> Vec<String> {
    types.resolve.interfaces[interface]
        .types
        .iter()
        .filter(|(name, id)| {
            let kind = types.definition(**id).1;
            *name != "failure" && matches!(kind, TypeDefKind::Record(_) | TypeDefKind::Enum(_))
        })
        .map(|(name, _)| name.to_upper_camel_case())
        .collect()
}

const CASES: [(&str, bool); 6] = [
    ("NotFound", false),
    ("Denied", false),
    ("Invalid", true),
    ("Conflict", true),
    ("Limit", true),
    ("Unavailable", false),
];

fn failed(module: &str) -> String {
    let arms: String = CASES
        .iter()
        .map(|(case, carries)| {
            let value = if *carries { "(message)" } else { "" };
            format!("        Found::{case}{value} => Failure::{case}{value},\n")
        })
        .collect();
    format!(
        "fn failed(found: raw::plugin::{module}::api::Failure) -> acloud::Error {{\n    \
         use acloud::peer::Failure;\n    \
         use raw::plugin::{module}::api::Failure as Found;\n    \
         let failure = match found {{\n{arms}    }};\n    \
         failure.into_error()\n}}\n"
    )
}

/// One constant for each event, to hear it with `#[on(..)]`.
fn named(found: &Function) -> crate::Function {
    let arguments = found.params.iter().map(|one| rust_name(&one.name));
    crate::Function {
        name: rust_name(&found.name),
        arguments: arguments.collect(),
    }
}

pub(crate) fn events(plugin: &str, published: &[Published]) -> Events {
    let constant = |name: &str| name.replace('-', "_").to_ascii_uppercase();
    let text = published
        .iter()
        .map(|event| {
            format!(
                "\n/// {}\n\
                 pub const {}: acloud::events::Event<acloud::events::Elsewhere> =\n    \
                 acloud::events::Event::of_peer({plugin:?}, {:?}, {:?});\n",
                event.text.get("en").map_or("", String::as_str),
                constant(&event.name),
                event.name,
                event.subject,
            )
        })
        .collect();
    Events {
        text,
        constants: published.iter().map(|e| constant(&e.name)).collect(),
    }
}

pub(crate) fn module(
    resolve: &Resolve,
    interface: InterfaceId,
    plugin: &str,
    version: &str,
) -> Result<Module, Unfit> {
    let types = Types { resolve, plugin };
    let module = plugin.replace('-', "_");
    let found = &resolve.interfaces[interface].functions;
    let functions = found
        .values()
        .map(|f| function(&types, &module, f).map_err(|_| f.name.clone()))
        .collect::<Result<Vec<_>, Unfit>>()?;
    let mut text = String::new();
    text.push_str(&format!(
        "mod raw {{\n    acloud::wit_bindgen::generate!({{\n        \
         path: \"deps/{plugin}.wit\",\n        \
         world: \"plugin:{plugin}/use-{plugin}@{version}\",\n        \
         runtime_path: \"acloud::wit_bindgen::rt\",\n        \
         generate_all,\n    }});\n}}\n\n"
    ));
    let shared = shared_types(&types, interface);
    if !shared.is_empty() {
        let list = shared.join(", ");
        text.push_str(&format!(
            "pub use raw::plugin::{module}::api::{{{list}}};\n\n"
        ));
    }
    text.push_str(&functions.join("\n"));
    text.push('\n');
    text.push_str(&failed(&module));
    Ok(Module {
        text,
        functions: found.values().map(named).collect(),
    })
}
