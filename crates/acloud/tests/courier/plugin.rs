//! Finds the server of a domain and talks to it, for the tests of the platform.

#[acloud::service]
mod courier {
    use acloud::prelude::*;
    use acloud::service::dns::{self, Mx};
    use acloud::service::{Connection, Trust, connect, connect_secure};

    fn trust(word: &str) -> Trust {
        match word {
            "verified" => Trust::Verified,
            _ => Trust::Any,
        }
    }

    async fn carry(domain: &str, word: &str) -> Result<String> {
        let servers = match dns::mx(domain).await? {
            None => return Ok("no servers".to_owned()),
            Some(Mx::TakesNone) => return Ok("wants no mail".to_owned()),
            Some(Mx::Servers(servers)) => servers,
        };
        let mut server = connect("delivery", &servers[0].name, 7503).await?;
        let greeting = server.line().await?.unwrap_or_default();
        server.send("secure\n").await?;
        server.line().await?;
        server.encrypt(trust(word)).await?;
        server.send("hello\n").await?;
        let answer = server.line().await?.unwrap_or_default();
        Ok(format!("{greeting} {} {answer}", server.peer()))
    }

    async fn names(name: &str) -> Result<String> {
        let Some(found) = dns::addresses(name).await? else {
            return Ok("no address".to_owned());
        };
        let seconds = found.ttl.as_secs();
        Ok(format!("{} for {seconds}", found[0]))
    }

    async fn answer(line: &str) -> Result<String> {
        let words: Vec<&str> = line.split(' ').collect();
        match words[..] {
            ["carry", domain, trust] => carry(domain, trust).await,
            ["names", name] => names(name).await,
            ["to", reach, name, port] => {
                let port = port.parse().unwrap_or_default();
                let server = connect_secure(reach, name, port, Trust::Verified).await?;
                Ok(format!("at {}", server.peer()))
            }
            _ => Ok("what?".to_owned()),
        }
    }

    #[port(7502, secure)]
    async fn desk(mut client: Connection) -> Result<()> {
        client.send("what\n").await?;
        while let Some(line) = client.line().await? {
            let answer = answer(&line)
                .await
                .unwrap_or_else(|error| format!("{:?}: {error}", error.kind()));
            client.send(format!("{answer}\n")).await?;
        }
        Ok(())
    }
}
