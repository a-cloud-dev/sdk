//! Real time of the SDK against handwritten bindings with PostgreSQL behind both.
//! Run it on a quiet machine:
//!
//! `DATABASE_URL=postgres://... cargo test --release -p acloud-cli --test wall_time -- --ignored --nocapture`

mod common;

use std::time::Duration;

use acloud_conformance::Plugin;
use common::database::{Scratch, connect};
use common::pair::{CASES, Case, build_both};
use common::{TestResult, Workshop};

const ROUNDS: usize = 1000;
const WARM_UP: usize = 50;
const ALLOWED: f64 = 1.05;

fn timed(plugin: &mut Plugin, case: &Case) -> Result<Duration, Box<dyn std::error::Error>> {
    let (answer, spent) = plugin.request(case.verb, case.address, case.body)?;
    assert_eq!(answer.status, case.status, "{}: {}", case.name, answer.body);
    Ok(spent.time)
}

fn median(mut times: Vec<Duration>) -> Duration {
    times.sort();
    times.get(times.len() / 2).copied().unwrap_or_default()
}

/// Takes turns, and changes who goes first, so that neither side gets the
/// quieter moments.
fn compare(
    ours: &mut Plugin,
    theirs: &mut Plugin,
    case: &Case,
) -> Result<(Duration, Duration), Box<dyn std::error::Error>> {
    let (mut mine, mut other) = (Vec::new(), Vec::new());
    for round in 0..WARM_UP + ROUNDS {
        let (first, second) = if round % 2 == 0 {
            let first = timed(ours, case)?;
            (first, timed(theirs, case)?)
        } else {
            let second = timed(theirs, case)?;
            (timed(ours, case)?, second)
        };
        if round >= WARM_UP {
            mine.push(first);
            other.push(second);
        }
    }
    Ok((median(mine), median(other)))
}

#[test]
#[ignore = "measures time, run it on a quiet machine"]
fn a_request_takes_about_as_long_as_with_handwritten_bindings() -> TestResult {
    let workshop = Workshop::new("wall")?;
    build_both(&workshop)?;
    let scratch = Scratch::with_notes()?;
    let mut ours = Plugin::load(&workshop.component("plain")?)?;
    let mut theirs = Plugin::load(&workshop.component("handwritten")?)?;
    ours.journal.database = Some(connect(&scratch)?);
    theirs.journal.database = Some(connect(&scratch)?);

    let mut slower = Vec::new();
    for case in &CASES {
        let (mine, other) = compare(&mut ours, &mut theirs, case)?;
        let ratio = mine.as_secs_f64() / other.as_secs_f64();
        println!(
            "{}: {mine:?} vs {other:?} handwritten ({:+.1} %)",
            case.name,
            (ratio - 1.0) * 100.0
        );
        if ratio > ALLOWED {
            slower.push(case.name);
        }
    }
    assert!(slower.is_empty(), "more than 5 % slower: {slower:?}");
    Ok(())
}
