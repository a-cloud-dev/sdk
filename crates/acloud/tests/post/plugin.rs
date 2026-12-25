use acloud::prelude::*;

#[derive(Table, acloud::serde::Deserialize)]
#[serde(crate = "acloud::serde")]
pub struct Letter {
    pub id: Id,
    pub recipient: String,
    pub text: String,
    /// `waiting`, `sent` or `failed`.
    pub state: String,
    pub due: Timestamp,
    pub tries: i64,
}

#[post("/letters")]
fn write(letter: Json<(String, String)>) -> Result<()> {
    let Json((recipient, text)) = letter;
    Letter::insert(NewLetter {
        recipient,
        text,
        state: "waiting".to_owned(),
        due: Timestamp::now(),
        tries: 0,
    })?;
    post::tell("outbox", "new")
}

#[acloud::service]
mod post {
    use std::time::Duration;

    use acloud::prelude::*;
    use acloud::service::dns::{self, Mx};
    use acloud::service::{Connection, News, Trust, connect, within};
    use acloud::{ErrorKind, db};

    use super::Letter;

    const MINUTE: Duration = Duration::from_secs(60);
    /// How long a letter belongs to the worker that took it. Longer than a
    /// delivery may take.
    const CLAIM: Duration = Duration::from_secs(600);
    const LONGEST: Duration = Duration::from_secs(300);
    const MOST_TRIES: i64 = 20;

    /// Takes one due letter. No other worker gets it until the claim is over.
    #[step]
    fn take_due() -> Result<Option<Letter>> {
        db::statement(
            r#"UPDATE "letter" SET "due" = $1, "tries" = "tries" + 1
               WHERE "id" = (SELECT "id" FROM "letter"
                             WHERE "state" = 'waiting' AND "due" <= $2
                             ORDER BY "due" LIMIT 1 FOR UPDATE SKIP LOCKED)
               RETURNING "id", "recipient", "text", "state", "due", "tries""#,
        )
        .bind(Timestamp::now().plus(CLAIM))
        .bind(Timestamp::now())
        .one()
    }

    #[step]
    fn finish(id: i64, state: String) -> Result<()> {
        db::statement(r#"UPDATE "letter" SET "state" = $1 WHERE "id" = $2"#)
            .bind(state)
            .bind(id)
            .execute()
            .map(|_| ())
    }

    #[step]
    fn try_later(id: i64, tries: i64) -> Result<()> {
        let pause = MINUTE * u32::try_from(tries * tries).unwrap_or(1);
        db::statement(r#"UPDATE "letter" SET "due" = $1 WHERE "id" = $2"#)
            .bind(Timestamp::now().plus(pause))
            .bind(id)
            .execute()
            .map(|_| ())
    }

    #[worker(8)]
    async fn delivery(mut news: News) -> Result<()> {
        news.listen("outbox")?;
        while news.next(MINUTE).await? {
            while let Some(letter) = take_due().await? {
                let id = letter.id.get();
                match within(LONGEST, deliver(&letter, &news)).await {
                    Ok(true) => finish(id, "sent".to_owned()).await?,
                    Ok(false) => finish(id, "failed".to_owned()).await?,
                    Err(_) if letter.tries < MOST_TRIES => try_later(id, letter.tries).await?,
                    Err(_) => finish(id, "failed".to_owned()).await?,
                }
                if news.is_ending() {
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    /// The servers for a domain in the order to try them. Without a record the
    /// domain itself takes the letters, if it has an address.
    async fn servers(domain: &str) -> Result<Vec<String>> {
        match dns::mx(domain).await? {
            Some(Mx::Servers(found)) => Ok(found.into_iter().map(|one| one.name).collect()),
            Some(Mx::TakesNone) => Ok(Vec::new()),
            None if dns::addresses(domain).await?.is_some() => Ok(vec![domain.to_owned()]),
            None => Ok(Vec::new()),
        }
    }

    /// `false` is final, an error is tried again.
    async fn deliver(letter: &Letter, news: &News) -> Result<bool> {
        let Some((_, domain)) = letter.recipient.split_once('@') else {
            return Ok(false);
        };
        let mut problem = None;
        for name in servers(domain).await? {
            match connect("delivery", &name, 25).await {
                Ok(server) => return talk(server, letter, news).await,
                Err(error) => problem = Some(error),
            }
        }
        problem.map_or(Ok(false), Err)
    }

    fn hung_up() -> Error {
        Error::new(ErrorKind::Unavailable, "the other side hung up")
    }

    async fn talk(mut server: Connection, letter: &Letter, news: &News) -> Result<bool> {
        server.line().await?;
        server.send("encrypt\n").await?;
        server.line().await?;
        server.encrypt(Trust::Any).await?;
        server.send(format!("to {}\n", letter.recipient)).await?;
        match server.line().await?.as_deref() {
            Some("yes") => {}
            Some(_) => return Ok(false),
            None => return Err(hung_up()),
        }
        // The last moment to stop without the risk of a second letter.
        if news.is_ending() {
            return Err(Error::new(ErrorKind::Unavailable, "not now"));
        }
        server.send(format!("{}\n", letter.text)).await?;
        let answer = server.line().await?;
        let answer = answer.ok_or_else(hung_up)?;
        Ok(answer == "taken")
    }
}
