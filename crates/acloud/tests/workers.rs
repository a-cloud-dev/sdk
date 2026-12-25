#![cfg(feature = "testing")]
//! Functions that run without a connection.

use std::path::Path;
use std::time::Duration;

use acloud::Result;
use acloud::testing::TestApp;

#[acloud::service]
mod works {
    use std::time::Duration;

    use acloud::prelude::*;
    use acloud::service::{Connection, News};

    const HOUR: Duration = Duration::from_secs(3_600);

    #[step]
    fn log_it(text: String) -> Result<()> {
        acloud::log::info!("{text}");
        Ok(())
    }

    #[worker(3)]
    async fn sweeper(mut news: News) -> Result<()> {
        news.listen("sweep")?;
        while news.next(HOUR).await? {
            log_it("swept".to_owned()).await?;
        }
        log_it("over".to_owned()).await
    }

    #[worker]
    async fn stumbling(_news: News) -> Result<()> {
        Err(Error::internal("stumbled"))
    }

    #[port(7620, plain)]
    async fn bell(mut client: Connection) -> Result<()> {
        while client.line().await?.is_some() {
            tell("sweep", "")?;
        }
        Ok(())
    }
}

fn app() -> Result<TestApp> {
    let mut app = TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/notes"))?;
    app.run_workers()?;
    Ok(app)
}

fn count(app: &TestApp, word: &str) -> usize {
    app.log().iter().filter(|line| line.contains(word)).count()
}

#[test]
fn every_worker_begins_by_itself_and_wakes_when_told_or_in_time() -> Result<()> {
    let mut app = app()?;
    assert_eq!(count(&app, "swept"), 3);

    app.let_pass(Duration::from_secs(3_599))?;
    assert_eq!(count(&app, "swept"), 3);
    app.let_pass(Duration::from_secs(1))?;
    assert_eq!(count(&app, "swept"), 6);

    app.news_were_missed()?;
    assert_eq!(count(&app, "swept"), 9);
    Ok(())
}

#[test]
fn workers_end_in_their_own_time_when_the_server_stops() -> Result<()> {
    let mut app = app()?;
    app.server_stops()?;
    assert_eq!(count(&app, "over"), 3);
    app.let_pass(Duration::from_secs(9_999))?;
    assert_eq!(count(&app, "swept"), 3);
    Ok(())
}

#[test]
fn a_worker_that_fails_begins_again_after_growing_pauses() -> Result<()> {
    let mut app = app()?;
    assert_eq!(count(&app, "stumbled"), 1);

    for (seconds, times) in [(1, 2), (1, 2), (1, 3), (4, 4), (8, 5)] {
        app.let_pass(Duration::from_secs(seconds))?;
        assert_eq!(count(&app, "stumbled"), times, "{seconds}");
    }
    Ok(())
}
