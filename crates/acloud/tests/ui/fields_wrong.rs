use acloud::prelude::*;

#[derive(Table)]
pub struct Event {
    pub id: Id,
    pub name: String,
}

#[derive(Fields)]
#[fields(Event)]
pub struct Misspelt {
    pub nmae: String,
}

#[derive(Fields)]
#[fields(Event)]
pub struct Mistyped {
    pub name: i64,
}

fn main() {}
