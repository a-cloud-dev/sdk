#[acloud::export]
pub mod api {
    use acloud::prelude::*;

    pub struct Card {
        name: String,
    }

    pub fn card() -> Result<Option<Card>> {
        Ok(None)
    }
}

fn main() {}
