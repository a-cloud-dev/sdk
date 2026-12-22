//! Every line of `conformance.toml`, and depth that must not exhaust a stack.

use acloud_gate::{expression, migration, statement};

#[derive(serde::Deserialize)]
struct Queries {
    reads: Vec<String>,
    writes: Vec<String>,
    refused: Vec<String>,
}

#[derive(serde::Deserialize)]
struct Texts {
    accepted: Vec<String>,
    refused: Vec<String>,
}

#[derive(serde::Deserialize)]
struct List {
    queries: Queries,
    migrations: Texts,
    expressions: Texts,
}

fn list() -> Result<List, toml::de::Error> {
    toml::from_str(include_str!("../conformance.toml"))
}

#[test]
fn statements_are_accepted_and_refused_like_on_the_server() -> Result<(), toml::de::Error> {
    let queries = list()?.queries;
    for text in &queries.reads {
        assert_eq!(statement(text).map(|c| c.writes), Ok(false), "{text}");
    }
    for text in &queries.writes {
        assert_eq!(statement(text).map(|c| c.writes), Ok(true), "{text}");
    }
    for text in &queries.refused {
        assert!(statement(text).is_err(), "accepted: {text}");
    }
    Ok(())
}

#[test]
fn migrations_and_stored_expressions_too() -> Result<(), toml::de::Error> {
    let list = list()?;
    for text in &list.migrations.accepted {
        assert!(migration(text).is_ok(), "{text}: {:?}", migration(text));
    }
    for text in &list.migrations.refused {
        assert!(migration(text).is_err(), "accepted: {text}");
    }
    for text in &list.expressions.accepted {
        assert!(expression(text).is_ok(), "{text}");
    }
    for text in &list.expressions.refused {
        assert!(expression(text).is_err(), "accepted: {text}");
    }
    Ok(())
}

#[test]
fn a_very_deep_statement_cannot_exhaust_a_stack() {
    let deep = [
        format!("SELECT 1{}", "+1".repeat(16_000)),
        format!("SELECT {}1{}", "(".repeat(16_000), ")".repeat(16_000)),
        format!("SELECT {}true", "NOT ".repeat(8_000)),
        format!("SELECT 1{}", " UNION SELECT 1".repeat(2_000)),
    ];
    let worker = std::thread::Builder::new().stack_size(2 * 1024 * 1024);

    let ran = worker.spawn(move || {
        for text in deep {
            let _ = statement(&text);
        }
    });

    assert!(ran.is_ok_and(|thread| thread.join().is_ok()));
}
