use acloud::prelude::*;

#[acloud::service]
mod bell {
    use acloud::prelude::*;
    use acloud::service::{Connection, Heard};

    #[step]
    fn ring(who: String) -> Result<()> {
        tell("door", &who)?;
        if who == "nobody" {
            return Err(Error::invalid("nobody rings"));
        }
        Ok(())
    }

    #[port(7501, secure)]
    async fn door(mut client: Connection) -> Result<()> {
        client.listen("door")?;
        client.send("listening\n").await?;
        while let Some(heard) = client.next().await? {
            let answer = match heard {
                Heard::Line(who) => match ring(who).await {
                    Ok(()) => "rung\n".to_owned(),
                    Err(_) => "refused\n".to_owned(),
                },
                Heard::Told(who) => format!("{who} is here\n"),
                _ => continue,
            };
            client.send(answer).await?;
        }
        Ok(())
    }
}
