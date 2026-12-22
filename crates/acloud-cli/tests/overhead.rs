//! What the SDK costs compared with bindings written by hand, in the same build.

mod common;

use std::time::Duration;

use acloud_conformance::{Plugin, Value};
use common::pair::{CASES, Case, build_both};
use common::{TestResult, Workshop};

const ROUNDS: usize = 200;

fn rows(count: i64) -> Vec<Vec<Value>> {
    (1..=count)
        .map(|id| {
            vec![
                Value::Int64(id),
                Value::Text(format!("note number {id}")),
                Value::Boolean(id % 2 == 0),
            ]
        })
        .collect()
}

struct Measured {
    fuel: u64,
    startup: u64,
    time: Duration,
    body: String,
    statements: Vec<String>,
}

fn measure(plugin: &mut Plugin, case: &Case) -> Result<Measured, Box<dyn std::error::Error>> {
    let mut times = Vec::with_capacity(ROUNDS);
    let mut last = None;
    for _ in 0..ROUNDS {
        plugin.journal = Default::default();
        plugin.journal.answers.push_back(rows(case.rows));
        let (answer, spent) = plugin.request(case.verb, case.address, case.body)?;
        assert_eq!(answer.status, case.status, "{:?}", plugin.journal.events);
        times.push(spent.time);
        last = Some((spent.fuel, spent.startup, answer.body));
    }
    times.sort();
    let (fuel, startup, body) = last.ok_or("nothing ran")?;
    Ok(Measured {
        fuel,
        startup,
        time: times[ROUNDS / 2],
        body,
        statements: plugin.journal.events.clone(),
    })
}

fn percent(ours: f64, theirs: f64) -> f64 {
    (ours / theirs - 1.0) * 100.0
}

/// The instructions of the handler itself, without starting the instance.
fn handling(measured: &Measured) -> u64 {
    measured.fuel - measured.startup
}

fn report(case: &Case, ours: &Measured, theirs: &Measured) {
    let total = percent(ours.fuel as f64, theirs.fuel as f64);
    let own = percent(handling(ours) as f64, handling(theirs) as f64);
    println!(
        "{}: fuel {} vs {} ({total:+.1} %), without start {} vs {} ({own:+.1} %), \
         median time {:?} vs {:?}",
        case.name,
        ours.fuel,
        theirs.fuel,
        handling(ours),
        handling(theirs),
        ours.time,
        theirs.time,
    );
}

const ALLOWED: f64 = 1.05;

/// What makes this case fail: more than the allowed share above the recorded value.
fn regression(case: &Case, ours: &Measured, theirs: &Measured) -> Option<String> {
    let found = handling(ours) as f64 / handling(theirs) as f64;
    let limit = case.recorded * ALLOWED;
    (found > limit).then(|| {
        format!(
            "{}: {found:.3} times the handwritten instructions, recorded {:.3}",
            case.name, case.recorded
        )
    })
}

#[test]
fn the_sdk_sends_what_handwritten_code_sends_and_costs_are_reported() -> TestResult {
    let workshop = Workshop::new("overhead")?;
    build_both(&workshop)?;
    let sdk = workshop.component("plain")?;
    let hand = workshop.component("handwritten")?;
    println!(
        "size: sdk {} bytes, handwritten {} bytes",
        sdk.len(),
        hand.len()
    );
    println!(
        "imports: sdk {:?}",
        acloud_cli::build::imports(&sdk).map_err(|e| e.to_string())?
    );
    let (mut sdk, mut hand) = (Plugin::load(&sdk)?, Plugin::load(&hand)?);

    let mut worse = Vec::new();
    for case in &CASES {
        let ours = measure(&mut sdk, case)?;
        let theirs = measure(&mut hand, case)?;
        assert_eq!(ours.body, theirs.body);
        assert_eq!(ours.statements, theirs.statements);
        report(case, &ours, &theirs);
        worse.extend(regression(case, &ours, &theirs));
    }
    assert!(worse.is_empty(), "{worse:#?}");
    Ok(())
}
