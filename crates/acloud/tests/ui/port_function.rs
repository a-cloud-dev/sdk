
#[acloud::service]
mod notes {
    use acloud::prelude::*;
    use acloud::service::Connection;

    #[port(7500, secure)]
    fn notes(client: Connection) -> Result<()> {
        drop(client);
        Ok(())
    }
}

fn main() {}
