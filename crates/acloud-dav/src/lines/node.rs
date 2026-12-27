use super::fault::{Fault, Parsed};
use super::line::{Prop, unescape, unfold};

/// How deep parts may stand in one another.
pub const MAX_DEPTH: usize = 6;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    Prop(Prop),
    Node(Node),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub name: String,
    pub items: Vec<Item>,
}

/// Reads one object whose outermost part is `root_name`, such as `VCARD` or
/// `VCALENDAR`, of at most `max_lines` unfolded lines.
pub fn parse(text: &str, root_name: &str, max_lines: usize) -> Parsed<Node> {
    let mut stack: Vec<Node> = Vec::new();
    let mut root: Option<Node> = None;
    for line in unfold(text, max_lines)? {
        let prop = Prop::parse(line)?;
        match prop.name.as_str() {
            "BEGIN" => {
                if stack.len() >= MAX_DEPTH || root.is_some() {
                    return Err(Fault::TooDeep);
                }
                stack.push(Node {
                    name: prop.value.to_ascii_uppercase(),
                    items: Vec::new(),
                });
            }
            "END" => {
                let done = stack.pop().ok_or(Fault::EndWithoutBegin)?;
                if done.name != prop.value.to_ascii_uppercase() {
                    return Err(Fault::MismatchedEnd);
                }
                match stack.last_mut() {
                    Some(parent) => parent.items.push(Item::Node(done)),
                    None => root = Some(done),
                }
            }
            _ => stack
                .last_mut()
                .ok_or(Fault::OutsideComponent)?
                .items
                .push(Item::Prop(prop)),
        }
    }
    match (root, stack.is_empty()) {
        (Some(node), true) if node.name == root_name => Ok(node),
        _ => Err(Fault::Incomplete),
    }
}

impl Node {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            items: Vec::new(),
        }
    }

    pub fn props(&self) -> impl Iterator<Item = &Prop> {
        self.items.iter().filter_map(|item| match item {
            Item::Prop(prop) => Some(prop),
            Item::Node(_) => None,
        })
    }

    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.items.iter().filter_map(|item| match item {
            Item::Node(node) => Some(node),
            Item::Prop(_) => None,
        })
    }

    pub fn get(&self, name: &str) -> Option<&Prop> {
        self.props().find(|prop| prop.name == name)
    }

    pub fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Prop> {
        self.props().filter(move |prop| prop.name == name)
    }

    pub fn text(&self, name: &str) -> Option<String> {
        self.get(name).map(|prop| unescape(&prop.value))
    }

    pub fn remove(&mut self, name: &str) {
        self.items
            .retain(|item| !matches!(item, Item::Prop(prop) if prop.name == name));
    }

    pub fn replace(&mut self, prop: Prop) {
        let position = self
            .items
            .iter()
            .position(|item| matches!(item, Item::Prop(found) if found.name == prop.name));
        self.items
            .retain(|item| !matches!(item, Item::Prop(found) if found.name == prop.name));
        match position {
            Some(index) => self
                .items
                .insert(index.min(self.items.len()), Item::Prop(prop)),
            None => self.items.push(Item::Prop(prop)),
        }
    }

    pub fn push(&mut self, prop: Prop) {
        self.items.push(Item::Prop(prop));
    }

    pub fn retain_props(&mut self, keep: impl Fn(&Prop) -> bool) {
        self.items
            .retain(|item| !matches!(item, Item::Prop(prop) if !keep(prop)));
    }

    pub fn map_props(&mut self, mut change: impl FnMut(&Prop) -> Option<Prop>) {
        for item in &mut self.items {
            if let Item::Prop(prop) = item
                && let Some(replacement) = change(prop)
            {
                *prop = replacement;
            }
        }
    }

    pub fn nodes_mut(&mut self) -> impl Iterator<Item = &mut Node> {
        self.items.iter_mut().filter_map(|item| match item {
            Item::Node(node) => Some(node),
            Item::Prop(_) => None,
        })
    }

    fn write(&self, out: &mut String) {
        out.push_str("BEGIN:");
        out.push_str(&self.name);
        out.push_str("\r\n");
        for item in &self.items {
            match item {
                Item::Prop(prop) => {
                    prop.write(out);
                    out.push_str("\r\n");
                }
                Item::Node(node) => node.write(out),
            }
        }
        out.push_str("END:");
        out.push_str(&self.name);
        out.push_str("\r\n");
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }
}
