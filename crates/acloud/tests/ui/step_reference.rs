
#[acloud::service]
mod notes {
    use acloud::prelude::*;

    #[step]
    fn keep(text: &str) -> Result<()> {
        let _ = text;
        Ok(())
    }
}

fn main() {}
