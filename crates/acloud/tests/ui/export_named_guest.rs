#[acloud::export]
pub mod api {
    use acloud::prelude::*;

    pub struct Guest {
        pub name: String,
    }

    pub fn guest() -> Result<Option<Guest>> {
        Ok(None)
    }
}

fn main() {}
