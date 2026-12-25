//! Starts the functions marked `#[worker]`, and starts them again after an error.

use std::time::Duration;

use super::news::News;
use super::runner::{Task, note};
use super::waiting::Waiting;
use super::{Connection, hall};
use crate::{Error, Result, host};

const FIRST_PAUSE: Duration = Duration::from_secs(1);
const LONGEST_PAUSE: Duration = Duration::from_secs(300);
/// A worker that ran this long has got over its last failure.
const WELL_AFTER: Duration = Duration::from_secs(60);

/// A function marked `#[worker]`.
#[derive(Clone, Copy)]
pub struct Worker {
    pub name: &'static str,
    /// How many of it run at the same time.
    pub at_once: u16,
    pub begin: fn(News) -> Task,
}

/// Every task of these workers.
pub(super) fn tasks(workers: &'static [Worker]) -> impl Iterator<Item = Task> {
    workers.iter().flat_map(|worker| {
        (0..worker.at_once).map(|_| {
            let task: Task = Box::pin(keep(*worker));
            task
        })
    })
}

fn pause_after(failures: u32) -> Duration {
    let doubled = 2_u32.checked_pow(failures.saturating_sub(1));
    let pause = doubled.and_then(|times| FIRST_PAUSE.checked_mul(times));
    pause.map_or(LONGEST_PAUSE, |pause| pause.min(LONGEST_PAUSE))
}

/// Ends when the worker does or when the server stops.
async fn keep(worker: Worker) -> Result<()> {
    let mut failures = 0;
    loop {
        let number = host::part_attend();
        hall::enter(number);
        // Dropping it closes and forgets the line.
        let line = Connection::outward(number);
        let outcome = run(worker, number, &mut failures).await;
        let Err(error) = outcome else {
            return Ok(());
        };
        if hall::is_over(number) {
            return Ok(());
        }
        failures += 1;
        note("a worker failed", worker.name, &error);
        host::part_trouble(worker.name, Some(reason(&error)));
        drop(line);
        pause(pause_after(failures)).await;
    }
}

fn reason(error: &Error) -> &str {
    error.detail().unwrap_or(error.message())
}

async fn run(worker: Worker, number: u64, failures: &mut u32) -> Result<()> {
    let mut work = (worker.begin)(News::new(number));
    if *failures > 0 {
        let first = Waiting::new(async { Ok(work.as_mut().await) });
        match first.within(WELL_AFTER).await {
            Ok(ended) => return ended,
            Err(_) => {
                *failures = 0;
                host::part_trouble(worker.name, None);
            }
        }
    }
    work.await
}

async fn pause(time: Duration) {
    let nothing = Waiting::new(std::future::pending::<Result<()>>());
    let _time_is_up = nothing.within(time).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pauses_grow_up_to_five_minutes() {
        let seconds = [1, 2, 3, 8, 9, 10, 40].map(|failures| pause_after(failures).as_secs());
        assert_eq!(seconds, [1, 2, 4, 128, 256, 300, 300]);
    }
}
