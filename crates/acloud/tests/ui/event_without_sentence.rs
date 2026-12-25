use acloud::prelude::*;

#[derive(Table)]
pub struct Note {
    id: Id,
}

#[event]
pub const NOTE_ADDED: Event<Note>;

fn main() {}
