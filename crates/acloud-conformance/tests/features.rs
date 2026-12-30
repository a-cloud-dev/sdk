//! A built plugin with the newer features, run against the stand-in server.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

use acloud_conformance::{Plugin, Val, Value};
use wit_component::ComponentEncoder;

type TestResult = Result<(), Box<dyn Error>>;

fn built() -> Result<Plugin, Box<dyn Error>> {
    static BUILD: std::sync::OnceLock<Result<Vec<u8>, String>> = std::sync::OnceLock::new();
    let component = BUILD.get_or_init(|| build().map_err(|error| error.to_string()));
    Ok(Plugin::load(component.as_ref().map_err(Clone::clone)?)?)
}

fn build() -> Result<Vec<u8>, Box<dyn Error>> {
    let guest = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/guest");
    let target = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("guest");
    let status = Command::new("cargo")
        .args(["build", "--release", "--target", "wasm32-unknown-unknown"])
        .arg("--target-dir")
        .arg(&target)
        .current_dir(guest)
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .status()?;
    if !status.success() {
        return Err("the guest did not build".into());
    }
    let module = std::fs::read(target.join("wasm32-unknown-unknown/release/guest.wasm"))?;
    Ok(ComponentEncoder::default()
        .validate(true)
        .module(&module)?
        .encode()?)
}

#[test]
fn the_clock_and_random_values_come_from_wasi() -> TestResult {
    let mut plugin = built()?;

    let (answer, _) = plugin.request("GET", "/stamp", "")?;

    assert_eq!(answer.status, 200, "{}", answer.body);
    assert_eq!(
        answer.body,
        r#"["2026-12-22T09:30:00.000001Z","00000000-0000-4001-8000-000000000002"]"#
    );
    Ok(())
}

#[test]
fn a_list_of_shared_rows_asks_once_and_queries_once() -> TestResult {
    let mut plugin = built()?;
    plugin.journal.held = vec!["1".into(), "2".into(), "3".into()];
    let row = vec![
        Value::Int64(1),
        Value::Text("Milk".into()),
        Value::Timestamp(0),
        Value::Uuid("6f1c1f4e-8d0b-4a55-9b53-0c6d2f9a3b10".into()),
        Value::Json(r#"["a"]"#.into()),
    ];
    plugin.journal.answers.push_back(vec![row]);

    let (answer, _) = plugin.request("GET", "/mine", "")?;

    assert_eq!(answer.status, 200, "{}", answer.body);
    assert_eq!(
        answer.body,
        "[{\"id\":1,\"title\":\"Milk\",\"at\":\"1970-01-01T00:00:00Z\",\
         \"code\":\"6f1c1f4e-8d0b-4a55-9b53-0c6d2f9a3b10\",\"tags\":[\"a\"]}]"
    );
    assert_eq!(
        plugin.journal.events,
        [
            "accessible note view",
            "accessible note view",
            "SELECT \"id\", \"title\", \"at\", \"code\", \"tags\" FROM \"note\" \
             WHERE \"id\" IN (SELECT jsonb_array_elements_text($1)::bigint)",
            "log: 1 notes ",
        ]
    );
    assert!(matches!(
        plugin.journal.parameters[0].as_slice(),
        [Value::Json(keys)] if keys == "[1,2,3]"
    ));
    Ok(())
}

#[test]
fn shared_things_and_questions_about_people_reach_the_server() -> TestResult {
    let mut plugin = built()?;

    let (answer, _) = plugin.request("POST", "/team/4", "")?;

    assert_eq!(answer.status, 204, "{}", answer.body);
    assert_eq!(
        plugin.journal.events,
        [
            "register shared note 4 with 1",
            "allowed note 4 view of 100",
            "allowed note 4 view of 50",
            "people note 4 view",
            "people note 4 view",
        ]
    );
    Ok(())
}

fn text(value: &str) -> Val {
    Val::String(value.to_owned())
}

fn record(fields: &[(&str, Val)]) -> Val {
    let fields = fields.iter();
    Val::Record(fields.map(|(n, v)| ((*n).to_owned(), v.clone())).collect())
}

#[test]
fn every_service_is_asked_through_its_interface() -> TestResult {
    let mut plugin = built()?;

    let (answer, _) = plugin.request("POST", "/everything", "")?;

    assert_eq!(answer.status, 200, "{}", answer.body);
    assert_eq!(answer.body, r#""hi 200 Grace Some(404)""#);
    assert_eq!(
        plugin.journal.events,
        [
            "upload a.txt",
            "write 2",
            "keep b1",
            "create a.txt from b1",
            "preview f2 from b1",
            "replace f2 after 1 with b1",
            "begin",
            "publish noted note 4",
            "changed note 4",
            "unindex 1",
            "notify added about 2 to 1",
            "UPDATE \"note\" SET \"title\" = $1",
            "render report with 1",
            "lookup 1",
            "accounts 3",
            "time-zones 3",
            "by-address mailto:grace@example.org",
            "members 5 Some(\"3\") 10",
            "log: r1 0 ",
            "enqueue count 5",
            "secret key",
            "secret of a person mine:3",
            "fetch https://example.org/",
            "commit",
        ]
    );
    Ok(())
}

#[test]
fn files_of_the_package_are_read_through_their_interface() -> TestResult {
    let mut plugin = built()?;

    let (answer, _) = plugin.request("GET", "/brought", "")?;

    assert_eq!(answer.body, r#""0 hi e1""#);
    assert_eq!(
        plugin.journal.events,
        ["package files None 200", "package read words.txt e1 0 2"]
    );
    Ok(())
}

#[test]
fn titles_and_departments_are_read_and_changed_through_their_interfaces() -> TestResult {
    let mut plugin = built()?;

    let (answer, _) = plugin.request("POST", "/promoted", "")?;

    assert_eq!(answer.body, r#""Admiral Navy Some((true, false))""#);
    assert_eq!(
        plugin.journal.events,
        [
            "positions 3",
            "changeable 3",
            r#"position 3 Some("Rear admiral") None"#
        ]
    );
    Ok(())
}

/// What the server asks the page: with a file and a visitor.
fn visit() -> Val {
    let file = record(&[
        ("id", text("b9")),
        ("name", text("a.png")),
        ("media-type", text("image/png")),
        ("size", Val::U64(3)),
    ]);
    record(&[
        ("method", Val::Enum("get".to_owned())),
        ("path", text("/board/Plan")),
        ("query", text("")),
        ("input", text("")),
        ("files", Val::List(vec![file])),
        ("only", Val::List(vec![text("title")])),
        ("visitor", Val::Option(Some(Box::new(text("!"))))),
    ])
}

fn board() -> Val {
    let cover = record(&[
        ("key", text("cover")),
        (
            "source",
            Val::Variant("blob".to_owned(), Some(Box::new(text("b9")))),
        ),
        ("presentation", Val::Enum("download".to_owned())),
    ]);
    let about = record(&[("kind", text("board")), ("id", text("1"))]);
    let only = Val::List(vec![text("count")]);
    let watch = record(&[("about", about), ("only", only)]);
    record(&[
        ("name", text("Board")),
        ("props", text(r#"{"title":"Plan!"}"#)),
        ("files", Val::List(vec![cover])),
        ("watch", Val::List(vec![watch])),
    ])
}

#[test]
fn the_server_reaches_each_kind_of_handler() -> TestResult {
    let mut plugin = built()?;
    let subject = record(&[("kind", text("item")), ("id", text("4"))]);
    let event = record(&[
        ("id", text("e1")),
        ("source", text("projects")),
        ("name", text("item-changed")),
        ("subject", subject),
        ("at", Val::S64(0)),
    ]);
    let run = record(&[
        ("name", text("count")),
        ("input", text("5")),
        ("attempt", Val::U32(2)),
    ]);

    let heard = plugin.offered("acloud:platform/event-handler@1.0.0", "handle", &[event])?;
    let ran = plugin.offered("acloud:platform/job-handler@1.0.0", "handle", &[run])?;
    let source = "acloud:platform/search-source@1.0.0";
    let found = plugin.offered(source, "entries", &[Val::Option(None), Val::U32(5)])?;
    let shell = "acloud:shell/contributions@1.0.0";
    let badge = plugin.offered(shell, "badge", &[])?;
    let span = [Val::S64(0), Val::S64(1), Val::U32(5)];
    let agenda = plugin.offered(shell, "agenda", &span)?;
    let shown = plugin.offered("acloud:page/handler@1.0.0", "handle", &[visit()])?;

    assert_eq!(heard, [Val::Result(Ok(None))]);
    assert_eq!(ran, [Val::Result(Ok(None))]);
    assert!(matches!(found[0], Val::Result(Ok(Some(_)))), "{found:?}");
    let page = Val::Variant("page".to_owned(), Some(Box::new(board())));
    assert_eq!(shown, [page]);
    let three = Val::Result(Ok(Some(Box::new(Val::U32(3)))));
    let nothing = Val::Result(Ok(Some(Box::new(Val::List(Vec::new())))));
    assert_eq!(badge, [three]);
    assert_eq!(agenda, [nothing]);
    assert!(
        plugin
            .journal
            .events
            .contains(&"log: counted 5 at try 2 ".to_owned()),
        "{:?}",
        plugin.journal.events
    );
    Ok(())
}

#[test]
fn a_farewell_is_said_through_its_interface() -> TestResult {
    let mut plugin = built()?;
    let event = record(&[
        ("id", text("e2")),
        ("source", text("platform")),
        ("name", text("person.removed")),
        (
            "subject",
            record(&[("kind", text("person")), ("id", text("8"))]),
        ),
        ("at", Val::S64(0)),
    ]);

    let heard = plugin.offered("acloud:platform/event-handler@1.0.0", "handle", &[event])?;

    assert_eq!(heard, [Val::Result(Ok(None))]);
    assert_eq!(
        plugin.journal.events,
        [
            "given-to e2",
            "log: Nobody [Gone] ",
            "things e2",
            "hand-over note 4 9",
            "farewell to note 4",
            "leave note 4 rosa@example.org Some(7)",
        ]
    );
    Ok(())
}

#[test]
fn a_decision_of_an_administrator_is_confirmed_once_it_is_handled() -> TestResult {
    let mut plugin = built()?;
    let event = record(&[
        ("id", text("e3")),
        ("source", text("platform")),
        ("name", text("thing.handed-over")),
        (
            "subject",
            record(&[("kind", text("note")), ("id", text("4"))]),
        ),
        ("at", Val::S64(0)),
    ]);

    let heard = plugin.offered("acloud:platform/event-handler@1.0.0", "handle", &[event])?;

    assert_eq!(heard, [Val::Result(Ok(None))]);
    assert_eq!(
        plugin.journal.events,
        [
            "new-owner e3",
            "log: 4 Some(\"9\") ",
            "leave later note 5 Locked",
            "settled e3",
        ]
    );
    Ok(())
}
