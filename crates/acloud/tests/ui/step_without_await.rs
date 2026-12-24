#![deny(unused_must_use)]

#[acloud::service]
mod notes {
    use acloud::prelude::*;
    use acloud::service::Connection;

    #[step]
    fn keep(text: String) -> Result<()> {
        drop(text);
        Ok(())
    }

    #[port(7500, secure)]
    async fn notes(mut client: Connection) -> Result<()> {
        while let Some(text) = client.line().await? {
            keep(text);
        }
        Ok(())
    }
}

fn main() {}
