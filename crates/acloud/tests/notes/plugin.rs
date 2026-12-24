use acloud::prelude::*;

#[derive(Table)]
pub struct Note {
    pub id: Id,
    pub owner: String,
    pub text: String,
}

#[acloud::service]
mod notes {
    use acloud::prelude::*;
    use acloud::service::Connection;

    use super::{NewNote, Note};

    #[step]
    fn keep(text: String) -> Result<()> {
        let owner = me()?.id;
        Note::insert(NewNote { owner, text }).map(|_| ())
    }

    #[port(7500, secure)]
    async fn notes(mut client: Connection) -> Result<()> {
        client.send("name and password\n").await?;
        let line = client.line().await?.unwrap_or_default();
        let (name, password) = line.split_once(' ').unwrap_or_default();
        let Ok(person) = client.sign_in(name, password).await else {
            return client.send("no\n").await;
        };
        client.send("welcome\n").await?;
        while let Some(text) = client.line().await? {
            keep(text).by(&person).await?;
            client.send("kept\n").await?;
        }
        Ok(())
    }
}
