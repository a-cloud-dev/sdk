use acloud::prelude::*;

#[derive(Table)]
pub struct Notice {
    id: Id,
    note: i64,
    recipient: String,
}

/// A card was changed.
#[event]
pub const CARD_CHANGED: Event<Notice>;

#[acloud::export]
pub mod api {
    use acloud::prelude::*;

    use super::{NewNotice, Notice};

    pub enum Sort {
        Person,
        Group,
    }

    pub struct Card {
        pub id: Id,
        pub name: String,
        pub nickname: Option<String>,
        pub tags: Vec<String>,
        pub sort: Sort,
    }

    pub fn notify(notes: Vec<Id>, user: String) -> Result<()> {
        if user.is_empty() {
            return Err(Error::invalid("nobody to tell"));
        }
        for note in notes {
            Notice::insert(NewNotice {
                note: note.get(),
                recipient: user.clone(),
            })?;
        }
        Ok(())
    }

    pub fn echo(cards: Vec<Card>, extra: Option<Card>) -> Result<Vec<Card>> {
        Ok(cards.into_iter().chain(extra).collect())
    }
}
