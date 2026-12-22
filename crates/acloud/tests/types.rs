#![cfg(feature = "testing")]

use std::path::Path;
use std::time::Duration;

use acloud::prelude::*;
use acloud::serde_json::json;
use acloud::testing::TestApp;

#[data]
#[derive(Debug, Clone, PartialEq)]
struct Details {
    room: String,
    seats: Vec<u32>,
}

#[derive(Table)]
pub struct Event {
    id: Id,
    title: String,
    starts: Timestamp,
    ends: Option<Timestamp>,
    code: Uuid,
    other: Option<Uuid>,
    details: Json<Details>,
    extra: Option<Json<Vec<String>>>,
}

#[post("/events")]
fn create(input: Json<NewEvent>) -> Result<Json<Event>> {
    Event::insert(input).map(Json)
}

#[get("/events/code/{code}", read_only)]
fn by_code(code: Uuid) -> Result<Json<Vec<Event>>> {
    Event::query().filter(Event::CODE.eq(code)).json()
}

#[data]
struct Between {
    from: Timestamp,
    until: Timestamp,
}

#[get("/events", read_only)]
fn between(range: Query<Between>) -> Result<Json<Vec<Event>>> {
    Event::query()
        .filter(Event::STARTS.ge(range.from))
        .filter(Event::STARTS.lt(range.until))
        .order_by(Event::STARTS)
        .json()
}

const CODE: &str = "6f1c1f4e-8d0b-4a55-9b53-0c6d2f9a3b10";

fn app() -> Result<TestApp> {
    TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/types"))
}

fn new_event(title: &str, starts: &str) -> acloud::serde_json::Value {
    json!({
        "title": title,
        "starts": starts,
        "code": CODE,
        "details": { "room": "A", "seats": [1, 2] },
    })
}

#[test]
fn times_uuids_and_json_go_to_the_database_and_back() -> Result<()> {
    let mut app = app()?;
    let mut sent = new_event("Meeting", "2026-12-22T10:30:00.25+01:00");
    sent["extra"] = json!(["a"]);

    let created = app.post("/events", &sent);
    assert_eq!(created.status, 200, "{:?}", app.log());
    let found = app.get(&format!("/events/code/{CODE}")).json()?;

    assert_eq!(found[0], created.json()?);
    assert_eq!(found[0]["starts"], "2026-12-22T09:30:00.250000Z");
    assert_eq!(found[0]["ends"], json!(null));
    assert_eq!(found[0]["other"], json!(null));
    assert_eq!(found[0]["code"], CODE);
    assert_eq!(found[0]["details"]["seats"], json!([1, 2]));
    assert_eq!(found[0]["extra"], json!(["a"]));
    Ok(())
}

#[test]
fn times_are_filtered_and_ordered() -> Result<()> {
    let mut app = app()?;
    for (title, starts) in [
        ("late", "2026-03-01T00:00:00Z"),
        ("early", "2026-02-01T00:00:00Z"),
        ("outside", "2027-01-01T00:00:00Z"),
    ] {
        app.post("/events", &new_event(title, starts));
    }

    let found = app
        .get("/events?from=2026-01-01T00:00:00Z&until=2026-12-31T00:00:00Z")
        .json()?;

    assert_eq!(found[0]["title"], "early");
    assert_eq!(found[1]["title"], "late");
    assert_eq!(found.as_array().map(Vec::len), Some(2));
    Ok(())
}

#[test]
fn values_that_are_not_what_they_claim_are_refused() -> Result<()> {
    let mut app = app()?;
    let mut wrong_code = new_event("x", "2026-01-01T00:00:00Z");
    wrong_code["code"] = json!("nothing");

    assert_eq!(app.post("/events", &wrong_code).status, 422);
    let no_zone = new_event("x", "2026-01-01T00:00:00");
    assert_eq!(app.post("/events", &no_zone).status, 422);
    assert_eq!(app.get("/events/code/nothing").status, 404);
    Ok(())
}

#[test]
fn a_time_keeps_its_meaning_over_the_whole_range() -> Result<()> {
    for text in [
        "0001-01-01T00:00:00Z",
        "1969-12-31T23:59:59.999999Z",
        "2000-02-29T12:00:00Z",
        "2100-03-01T00:00:00.000001Z",
        "9999-12-31T23:59:59.999999Z",
    ] {
        let time: Timestamp = text.parse()?;
        assert_eq!(time.to_string(), text);
    }
    for wrong in [
        "2026-02-29T00:00:00Z",
        "2026-13-01T00:00:00Z",
        "2026-01-01T24:00:00Z",
        "2026-01-01T00:00:00.Z",
        "2026-01-01T00:00:00Zx",
        "0000-01-01T00:00:00Z",
        "9999-12-31T23:59:59-01:00",
    ] {
        assert!(wrong.parse::<Timestamp>().is_err(), "{wrong}");
    }
    let start = Timestamp::from_unix_seconds(0);
    assert_eq!(
        start.plus(Duration::from_secs(90)).to_string(),
        "1970-01-01T00:01:30Z"
    );
    assert_eq!(start.minus(Duration::from_secs(1)).unix_seconds(), -1);
    Ok(())
}

#[test]
fn every_day_of_four_centuries_reads_back_as_written() -> Result<()> {
    let first: Timestamp = "1800-01-01T00:00:00Z".parse()?;
    let mut previous = String::new();
    for day in 0..146_097 {
        let time = first.plus(Duration::from_secs(day * 86_400));
        let text = time.to_string();
        assert_eq!(text.parse::<Timestamp>()?, time);
        assert!(text > previous, "{previous} then {text}");
        previous = text;
    }
    Ok(())
}

#[test]
fn a_random_value_is_a_version_four_uuid_and_new_each_time() -> Result<()> {
    let (first, second) = (Uuid::random(), Uuid::random());

    assert_ne!(first, second);
    let text = first.to_string();
    assert_eq!(&text[14..15], "4");
    assert!("89ab".contains(&text[19..20]), "{text}");
    assert_eq!(text.parse::<Uuid>()?, first);
    assert!(Timestamp::now().unix_seconds() > 1_700_000_000);
    Ok(())
}

#[test]
fn log_macros_format_their_text() -> Result<()> {
    let mut app = app()?;

    app.run(|| {
        let id = 5;
        acloud::log::debug!("plain");
        acloud::log::info!("note {id} created");
        acloud::log::warn!("{} left", 2);
        acloud::log::error!("broken");
        Ok(())
    })?;

    assert_eq!(
        app.log(),
        [
            "Debug plain",
            "Info note 5 created",
            "Warn 2 left",
            "Error broken"
        ]
    );
    Ok(())
}
