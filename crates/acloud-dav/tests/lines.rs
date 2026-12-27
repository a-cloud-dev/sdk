use acloud_dav::lines::{Fault, Prop, escape, parse, unescape};

const CARD: &str = "BEGIN:VCARD\r\nVERSION:3.0\r\nitem1.TEL;TYPE=\"a;b\":+1 2\r\nNOTE:one\r\n  two\r\nEND:VCARD\r\n";

#[test]
fn a_line_that_was_not_changed_is_written_back_byte_for_byte() {
    let card = parse(CARD, "VCARD", 100).unwrap();

    assert_eq!(card.get("NOTE").unwrap().value, "one two");
    assert_eq!(card.get("ITEM1.TEL").unwrap().param("TYPE"), Some("a;b"));
    assert_eq!(card.render(), CARD);
}

#[test]
fn a_changed_line_is_folded_after_75_bytes_without_splitting_a_character() {
    let mut card = parse(CARD, "VCARD", 100).unwrap();
    let note = card
        .get("NOTE")
        .unwrap()
        .clone()
        .with_value(&"ü".repeat(80));

    card.replace(note);

    let written = card.render();
    assert!(written.split("\r\n").all(|line| line.len() <= 75));
    let again = parse(&written, "VCARD", 100).unwrap();
    assert_eq!(again.get("NOTE").unwrap().value, "ü".repeat(80));
}

#[test]
fn what_is_not_a_whole_object_is_named() {
    let read = |text: &str| parse(text, "VCARD", 3).unwrap_err();

    assert_eq!(read("BEGIN:VCARD\n"), Fault::Incomplete);
    assert_eq!(read("BEGIN:VCARD\nEND:VCALENDAR\n"), Fault::MismatchedEnd);
    assert_eq!(read("VERSION:3.0\n"), Fault::OutsideComponent);
    assert_eq!(
        read("BEGIN:VCARD\nA:1\nB:2\nEND:VCARD\n"),
        Fault::TooManyLines
    );
    assert_eq!(read("BEGIN:VCARD\nA\nEND:VCARD\n"), Fault::NoColon);
}

#[test]
fn text_is_escaped_and_read_back() {
    let text = "a;b,c\\d\ne";

    assert_eq!(unescape(&escape(text)), text);
    assert!(Prop::parse(acloud_dav::lines::unfold("x:1", 1).unwrap().remove(0)).is_ok());
}
