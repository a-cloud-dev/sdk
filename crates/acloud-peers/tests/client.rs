use acloud_peers::{Offer, client};

const WIT: &str = r#"package plugin:address-book@1.2.0;

interface api {
  variant failure {
    not-found,
    denied,
    invalid(string),
    conflict(string),
    limit(string),
    unavailable,
  }
  record person { id: s64, name: string }
  find: func(name: string, most: u32) -> result<list<person>, failure>;
  forget: func(id: s64) -> result<_, failure>;
}
"#;

const EVENTS: &str = r#"plugin = "address-book"
version = "1.2.0"

[[events]]
name = "person-moved"
subject = "person"
[events.text]
en = "Somebody moved."
"#;

fn offer<'a>(wit: Option<&'a str>, events: Option<&'a str>) -> Offer<'a> {
    Offer {
        plugin: "address-book",
        wit,
        events,
        is_optional: false,
    }
}

fn refusal(wit: &str) -> String {
    let refused = client(&offer(Some(wit), None));
    refused
        .err()
        .map(|fault| fault.to_string())
        .unwrap_or_default()
}

#[test]
fn functions_types_and_events_become_one_module() {
    let made = client(&offer(Some(WIT), Some(EVENTS)));
    let made = made.unwrap_or_else(|fault| panic!("{fault}"));

    assert_eq!(made.version, "1.2.0");
    let names: Vec<&str> = made.functions.iter().map(|one| one.name.as_str()).collect();
    assert_eq!(names, ["find", "forget"]);
    assert_eq!(made.functions[0].arguments, ["name", "most"]);
    assert_eq!(made.events, ["PERSON_MOVED"]);
    for part in [
        "world: \"plugin:address-book/use-address-book@1.2.0\"",
        "pub use raw::plugin::address_book::api::{Person};",
        "pub fn find(name: &str, most: u32) -> acloud::Result<Vec<Person>>",
        "pub const PERSON_MOVED",
    ] {
        assert!(made.code.contains(part), "{part}: {}", made.code);
    }
    assert!(!made.code.contains("optional-peer"));
}

#[test]
fn an_optional_plugin_is_recorded_and_events_alone_need_no_functions() {
    let wanted = Offer {
        is_optional: true,
        ..offer(Some(WIT), None)
    };
    let made = client(&wanted).unwrap_or_else(|fault| panic!("{fault}"));
    assert!(made.code.contains("optional-peer"));

    let heard = client(&offer(None, Some(EVENTS))).unwrap_or_else(|fault| panic!("{fault}"));
    assert!(heard.functions.is_empty() && !heard.code.contains("wit_bindgen"));
}

#[test]
fn a_fault_names_the_file_and_the_line() {
    let broken = WIT.replace("forget: func(id: s64)", "forget: func(id: nothing)");
    let told = refusal(&broken);
    assert!(told.contains("deps/address-book.wit:14:"), "{told}");

    let unfit = WIT.replace(
        "forget: func(id: s64) -> result<_, failure>;",
        "forget: func(id: s64);",
    );
    let told = refusal(&unfit);
    assert!(
        told.starts_with("deps/address-book.wit:14: forget"),
        "{told}"
    );

    let other = WIT.replace("plugin:address-book", "plugin:other");
    assert!(refusal(&other).starts_with("deps/address-book.wit:1:"));

    let hostile = EVENTS.replace("Somebody moved.", "a\\nb");
    let refused = client(&offer(None, Some(&hostile)));
    let told = refused
        .err()
        .map(|fault| fault.to_string())
        .unwrap_or_default();
    assert!(told.starts_with("deps/address-book.events.toml:"), "{told}");
}

#[test]
fn nothing_to_read_says_what_to_run() {
    let refused = client(&offer(None, None));
    let told = refused
        .err()
        .map(|fault| fault.to_string())
        .unwrap_or_default();

    assert!(told.contains("acloud-plugin add address-book"), "{told}");
}
