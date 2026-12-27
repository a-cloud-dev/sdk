use acloud::http::Response;

use crate::change::Change;
use crate::entry::{Entry, Value};
use crate::multistatus::{Multistatus, opening};
use crate::name::{names, unknown};
use crate::plan::Plan;
use crate::refusal::{Answer, Refusal, XML};
use crate::report::Values;
use crate::server::Call;
use crate::tree::Tree;
use crate::xml::{Element, escape_into};
use crate::{Name, path, principal};

const AT_ONCE: usize = 900;

fn is_deep(call: &Call<'_>) -> Answer<bool> {
    match call.header("depth").map(str::trim) {
        Some("0") => Ok(false),
        Some("1") => Ok(true),
        _ => Err(Refusal::endless_depth()),
    }
}

/// The thing at `path`, a folder or a file.
fn entry(tree: &impl Tree, parts: &[&str]) -> Answer<Entry> {
    match tree.folder(parts) {
        Err(refusal) if refusal.status() == 404 => {
            let Some((name, folder)) = parts.split_last() else {
                return Err(refusal);
            };
            tree.several(folder, &[name])?.pop().ok_or(refusal)
        }
        found => found,
    }
}

/// The home says who is asking.
fn with_principal(entry: Entry, account: &str) -> Entry {
    let href = Value::Href(vec![principal(account)]);
    entry
        .prop(names::CURRENT_USER_PRINCIPAL, href.clone())
        .prop(names::PRINCIPAL_URL, href)
}

fn filled(tree: &impl Tree, plan: &Plan, folder: &[&str], entries: &mut [Entry]) -> Answer<()> {
    let mut asked: Vec<Name> = Vec::new();
    let mut wanting = Vec::new();
    for entry in entries.iter() {
        let later: Vec<&Name> = entry
            .later
            .iter()
            .filter(|name| plan.wants(**name))
            .collect();
        if !later.is_empty() {
            wanting.push(entry.name.as_str());
        }
        for name in later {
            if !asked.contains(name) {
                asked.push(*name);
            }
        }
    }
    if wanting.is_empty() {
        return Ok(());
    }
    let found = tree.values_of(folder, &wanting, &asked)?;
    let mut by_name = std::collections::HashMap::<String, Vec<(Name, Value)>>::new();
    for (of, name, value) in found {
        by_name.entry(of).or_default().push((name, value));
    }
    for entry in entries {
        if let Some(values) = by_name.remove(&entry.name) {
            entry.props.extend(values);
        }
    }
    Ok(())
}

fn push_all(
    call: &Call<'_>,
    tree: &impl Tree,
    plan: &Plan,
    out: &mut Multistatus,
    folder: &[&str],
) -> Answer<()> {
    let mut entries = tree.children(folder)?;
    let prefix = call.address(folder);
    for some in entries.chunks_mut(AT_ONCE) {
        filled(tree, plan, folder, some)?;
        for entry in some.iter() {
            let mut href = prefix.clone();
            path::encode(&mut href, &entry.name);
            if entry.is_folder {
                href.push('/');
            }
            out.push(plan, &href, entry);
            out.flush()?;
        }
    }
    Ok(())
}

pub(crate) fn handle(call: &Call<'_>, tree: &impl Tree) -> Answer<Response> {
    let is_deep = is_deep(call)?;
    let plan = Plan::propfind(call, call.question()?.as_ref())?;
    let parts = call.path();
    let mut found = entry(tree, &parts)?;
    if parts.is_empty() {
        found = with_principal(found, call.account());
    }
    let is_folder = found.is_folder;
    let mut href = call.address(&parts);
    if !is_folder {
        href.pop();
    }
    let mut out = Multistatus::new(call.dav);
    let folder = parts.split_last().map_or(&[][..], |(_, above)| above);
    let mut itself = [found];
    filled(
        tree,
        &plan,
        if is_folder { &parts } else { folder },
        &mut itself,
    )?;
    out.push(&plan, &href, &itself[0]);
    if is_folder && is_deep {
        push_all(call, tree, &plan, &mut out, &parts)?;
    }
    out.finish(&plan, tree)
}

/// The `set` and `remove` of a `PROPPATCH`, a `MKCOL` or a `MKCALENDAR`.
pub(crate) fn changes(root: Option<&Element>) -> Vec<Change<'_>> {
    let actions = root
        .map(|root| root.children.as_slice())
        .unwrap_or_default();
    actions
        .iter()
        .filter(|action| action.is(crate::DAV, "set") || action.is(crate::DAV, "remove"))
        .filter_map(|action| {
            Some((
                action.is(crate::DAV, "set"),
                action.child(crate::DAV, "prop")?,
            ))
        })
        .flat_map(|(is_set, prop)| {
            prop.children
                .iter()
                .map(move |element| Change { element, is_set })
        })
        .collect()
}

fn block(out: &mut String, tags: &[String], status: &str) {
    if tags.is_empty() {
        return;
    }
    out.push_str("<d:propstat><d:prop>");
    tags.iter().for_each(|tag| out.push_str(tag));
    out.push_str("</d:prop><d:status>HTTP/1.1 ");
    out.push_str(status);
    out.push_str("</d:status></d:propstat>");
}

pub(crate) fn change(call: &Call<'_>, tree: &impl Tree) -> Answer<Response> {
    let question = call.question()?;
    let changes = changes(question.as_ref());
    let parts = call.path();
    let made = tree.change(&parts, &changes)?;
    let tag = |change: &Change<'_>| match call.dav.names.iter().find(|name| change.is(**name)) {
        Some(name) => format!("<{}/>", name.tag),
        None => unknown(change.element),
    };
    let (mut accepted, mut refused) = (Vec::new(), Vec::new());
    for (at, one) in changes.iter().enumerate() {
        if made.get(at).copied().unwrap_or_default() {
            accepted.push(tag(one));
        } else {
            refused.push(tag(one));
        }
    }
    let mut out = opening(call.dav);
    out.push_str("<d:response><d:href>");
    escape_into(&mut out, &call.address(&parts));
    out.push_str("</d:href>");
    if refused.is_empty() {
        block(&mut out, &accepted, "200 OK");
    } else {
        block(&mut out, &accepted, "424 Failed Dependency");
        block(&mut out, &refused, "403 Forbidden");
    }
    out.push_str("</d:response></d:multistatus>");
    Ok(Response::new(207, XML, out))
}
