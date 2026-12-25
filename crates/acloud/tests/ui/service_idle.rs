#[acloud::service]
mod idle {
    use acloud::prelude::*;

    #[step]
    fn count() -> Result<i64> {
        Ok(1)
    }
}

fn main() {}
