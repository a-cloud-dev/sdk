#[acloud::export]
pub mod api {
    use acloud::prelude::*;

    pub fn count() -> Result<usize> {
        Ok(0)
    }
}

fn main() {}
