//! The TypeScript types of views and of what they hold.

use std::collections::BTreeSet;

use heck::ToUpperCamelCase;

use crate::facts::{Facts, Shape, Type};

struct Writer<'f> {
    facts: &'f Facts,
    rows: BTreeSet<String>,
    wanted: Vec<&'f Shape>,
    seen: BTreeSet<&'f str>,
}

impl<'f> Writer<'f> {
    fn want(&mut self, shape: &'f Shape) {
        if !self.rows.contains(&shape.name) && self.seen.insert(&shape.name) {
            self.wanted.push(shape);
        }
    }

    fn named(&mut self, name: &str) -> String {
        if self.rows.contains(name) {
            return name.to_owned();
        }
        let facts = self.facts;
        match facts.shapes.get(name) {
            Some(Some(shape)) => {
                self.want(shape);
                name.to_owned()
            }
            _ => "unknown".to_owned(),
        }
    }

    fn written(&mut self, kind: &Type) -> String {
        match kind {
            Type::Boolean => "boolean".to_owned(),
            Type::Number => "number".to_owned(),
            Type::String => "string".to_owned(),
            Type::Unknown => "unknown".to_owned(),
            Type::List(of) => format!("Array<{}>", self.written(of)),
            Type::Optional(of) => format!("{} | null", self.written(of)),
            Type::Map(of) => format!("Record<string, {}>", self.written(of)),
            Type::Named(name) => self.named(name),
        }
    }

    fn declaration(&mut self, shape: &Shape) -> String {
        if !shape.choices.is_empty() {
            let quoted: Vec<String> = shape.choices.iter().map(|c| format!("\"{c}\"")).collect();
            return format!("export type {} = {}\n", shape.name, quoted.join(" | "));
        }
        let fields: Vec<String> = shape
            .fields
            .iter()
            .map(|(name, kind)| format!("{name}: {}", self.written(kind)))
            .collect();
        format!("export type {} = {{ {} }}\n", shape.name, fields.join("; "))
    }
}

/// Every view, and every `#[data]` struct a view holds.
pub(super) fn types(facts: &Facts) -> String {
    let mut writer = Writer {
        facts,
        rows: facts
            .tables
            .iter()
            .flat_map(|table| {
                let name = table.name.to_upper_camel_case();
                [format!("New{name}"), name]
            })
            .collect(),
        wanted: Vec::new(),
        seen: BTreeSet::new(),
    };
    for shape in facts.shapes.values().flatten().filter(|shape| shape.view) {
        writer.want(shape);
    }
    let mut text = String::new();
    let mut at = 0;
    while let Some(shape) = writer.wanted.get(at).copied() {
        text.push_str(&writer.declaration(shape));
        at += 1;
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(name: &str, view: bool, fields: &[(&str, Type)]) -> (String, Option<Shape>) {
        let fields = fields
            .iter()
            .map(|(name, kind)| ((*name).to_owned(), kind.clone()))
            .collect();
        let shape = Shape {
            name: name.to_owned(),
            view,
            fields,
            choices: Vec::new(),
        };
        (name.to_owned(), Some(shape))
    }

    fn named(name: &str) -> Box<Type> {
        Box::new(Type::Named(name.to_owned()))
    }

    #[test]
    fn an_enum_is_written_as_its_values() {
        let (name, held) = shape("Kind", true, &[]);
        let held = held.map(|shape| Shape {
            choices: vec!["inbox".to_owned(), "sent".to_owned()],
            ..shape
        });
        let facts = Facts {
            shapes: [(name, held)].into(),
            ..Facts::default()
        };

        assert_eq!(types(&facts), "export type Kind = \"inbox\" | \"sent\"\n");
    }

    #[test]
    fn a_view_brings_the_structs_it_holds_and_no_others() {
        let facts = Facts {
            shapes: [
                shape(
                    "Board",
                    true,
                    &[
                        ("lanes", Type::List(named("Lane"))),
                        ("open", Type::Optional(Box::new(Type::Number))),
                        ("mood", Type::Named("Mood".to_owned())),
                    ],
                ),
                shape("Lane", false, &[("title", Type::String)]),
                shape("Input", false, &[("title", Type::String)]),
            ]
            .into(),
            ..Facts::default()
        };

        assert_eq!(
            types(&facts),
            "export type Board = { lanes: Array<Lane>; open: number | null; mood: unknown }\n\
             export type Lane = { title: string }\n"
        );
    }
}
