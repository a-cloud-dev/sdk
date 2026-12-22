//! What changed between two forms of an interface, in plain words.

use super::shape::{Function, Interface, Named};

fn members(kind: &str, owner: &str, old: &Named, new: &Named, out: &mut Vec<String>) {
    let find = |list: &Named, name: &str| {
        let found = list.members.iter().find(|(member, _)| member == name);
        found.map(|(_, ty)| ty.clone())
    };
    let mut found = Vec::new();
    for (name, ty) in &old.members {
        match find(new, name) {
            None => found.push(format!("the {kind} {name} was removed from {owner}")),
            Some(now) if now != *ty => {
                found.push(format!("{owner}.{name} changed from {ty} to {now}"));
            }
            Some(_) => {}
        }
    }
    for (name, _) in &new.members {
        if find(old, name).is_none() {
            found.push(format!("the {kind} {name} was added to {owner}"));
        }
    }
    if found.is_empty() && old.members != new.members {
        found.push(format!("the {kind}s of {owner} changed their order"));
    }
    out.append(&mut found);
}

fn function(name: &str, old: &Function, new: &Function, out: &mut Vec<String>) {
    if old.arguments != new.arguments {
        let as_record = |f: &Function| Named {
            what: "argument",
            members: f.arguments.clone(),
        };
        let owner = format!("the function {name}");
        members("argument", &owner, &as_record(old), &as_record(new), out);
    }
    if old.result != new.result {
        out.push(format!(
            "the function {name} answers {} instead of {}",
            new.result, old.result
        ));
    }
}

/// What makes users of `old` fail with `new`.
pub fn breaking(old: &Interface, new: &Interface) -> Vec<String> {
    let mut out = Vec::new();
    for (name, before) in &old.functions {
        match new.functions.get(name) {
            None => out.push(format!("the function {name} was removed")),
            Some(now) => function(name, before, now, &mut out),
        }
    }
    for (name, before) in &old.types {
        if let Some(now) = new.types.get(name)
            && now != before
        {
            members(before.what, name, before, now, &mut out);
        }
    }
    out
}

pub fn added(old: &Interface, new: &Interface) -> Vec<String> {
    new.functions
        .keys()
        .filter(|name| !old.functions.contains_key(*name))
        .map(|name| format!("the function {name} was added"))
        .collect()
}
