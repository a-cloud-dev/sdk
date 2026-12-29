//! The sizes the test app holds against those of a platform checkout, so that no
//! author meets one first in production.
//!
//! `ACLOUD_PLATFORM=../platform cargo test -p acloud-conformance --test limits -- --ignored`

use std::error::Error;
use std::path::Path;

const KIT: &str = "../acloud/src";

/// A file and the name of a constant in it.
type At = (&'static str, &'static str);

/// What the kit holds, where, and what the server holds, where.
const SAME: &[(At, At)] = &[
    (
        ("sharing/live.rs", "MOST_STATE"),
        ("platform/src/live/rooms/mod.rs", "MAX_SNAPSHOT_BYTES"),
    ),
    (
        ("sharing/live.rs", "INLINE_STATE"),
        ("platform/src/live/wire.rs", "INLINE_STATE"),
    ),
    (
        ("host/measure.rs", "MOST"),
        ("runtime/src/limits.rs", "max_value_bytes"),
    ),
    (
        ("testing/stand_ins/limits.rs", "READ"),
        ("platform/src/blobs/mod.rs", "MAX_READ"),
    ),
    (
        ("testing/stand_ins/limits.rs", "BLOB"),
        ("platform/src/blobs/staged.rs", "MAX_UPLOAD_BYTES"),
    ),
    (
        ("testing/stand_ins/limits.rs", "MEDIA_TYPE"),
        ("platform/src/blobs/staged.rs", "MAX_MEDIA_TYPE"),
    ),
    (
        ("testing/stand_ins/limits.rs", "TITLE"),
        ("platform/src/notifications/mod.rs", "MAX_TITLE"),
    ),
    (
        ("testing/stand_ins/limits.rs", "PATH"),
        ("platform/src/notifications/mod.rs", "MAX_PATH"),
    ),
    (
        ("testing/stand_ins/limits.rs", "ARGUMENTS"),
        ("platform/src/notifications/mod.rs", "MAX_ARGUMENTS"),
    ),
    (
        ("testing/stand_ins/limits.rs", "RECIPIENTS"),
        ("platform/src/notifications/mod.rs", "MAX_RECIPIENTS"),
    ),
    (
        ("testing/stand_ins/limits.rs", "SUBJECTS"),
        ("platform/src/notifications/mod.rs", "MAX_SUBJECTS"),
    ),
    (
        ("testing/stand_ins/limits.rs", "TEXT"),
        ("platform/src/search/indexing.rs", "MAX_TEXT"),
    ),
    (
        ("testing/stand_ins/limits.rs", "EFFECTS"),
        ("platform/src/transactions/mod.rs", "MAX_EFFECTS"),
    ),
    (
        ("testing/stand_ins/limits.rs", "EFFECT_BYTES"),
        ("platform/src/transactions/mod.rs", "MAX_EFFECT_BYTES"),
    ),
    (
        ("testing/stand_ins/limits.rs", "LOOKUP"),
        ("platform/src/directory/mod.rs", "MAX_LOOKUP"),
    ),
    (
        ("testing/stand_ins/limits.rs", "DIRECTORY_TEXT"),
        ("platform/src/directory/mod.rs", "MAX_TEXT"),
    ),
    (
        ("testing/stand_ins/limits.rs", "FOUND"),
        ("platform/src/directory/mod.rs", "MAX_FOUND"),
    ),
    (
        ("testing/stand_ins/limits.rs", "ASKED_PEOPLE"),
        ("rights/src/identity.rs", "MAX_LOOKUP"),
    ),
    (
        ("testing/stand_ins/outside.rs", "MAX_VALUE"),
        ("platform/src/secrets/mod.rs", "MAX_VALUE"),
    ),
    (
        ("testing/stand_ins/outside.rs", "MAX_SECRETS"),
        ("platform/src/secrets/mod.rs", "MAX_SECRETS"),
    ),
    (
        ("testing/stand_ins/outside.rs", "MAX_SECRETS_OF_PERSON"),
        ("platform/src/secrets/mod.rs", "MAX_SECRETS_OF_PERSON"),
    ),
    (
        ("testing/stand_ins/mail.rs", "MAX_ATTACHED"),
        ("platform/src/mail_submission/mod.rs", "MAX_ATTACHED"),
    ),
    (
        ("testing/stand_ins/signing_in.rs", "LONGEST_COMMAND"),
        ("runtime/src/service/sign_in.rs", "LONGEST_COMMAND"),
    ),
    (
        ("testing/stand_ins/signing_in.rs", "MOST_MISSES"),
        ("runtime/src/service/signing.rs", "MOST_MISSES"),
    ),
    (
        ("testing/stand_ins/signing_in.rs", "WATCHED_FOR_A_WORD"),
        ("runtime/src/service/sign_in/echo.rs", "WATCHED_FOR_A_WORD"),
    ),
    (
        ("testing/stand_ins/signing_in.rs", "SHORTEST_ANYWHERE"),
        ("runtime/src/service/sign_in/echo.rs", "SHORTEST_ANYWHERE"),
    ),
    (
        ("testing/stand_ins/signing_in.rs", "SHORTEST_WORD"),
        ("runtime/src/service/sign_in/echo.rs", "SHORTEST_WORD"),
    ),
    (
        ("service/sign_in.rs", "LONGEST_USER"),
        ("runtime/src/service/sign_in.rs", "LONGEST_USER"),
    ),
];

/// The value of `name` in a file: a product of numbers and `MIB`.
fn size(source: &str, name: &str) -> Option<i64> {
    source.lines().find_map(|line| {
        let line = line.trim();
        let constant = line
            .split_once("const ")
            .and_then(|(_, rest)| rest.strip_prefix(name)?.strip_prefix(':'))
            .and_then(|rest| rest.split_once('=').map(|(_, value)| value));
        let written = constant.or_else(|| line.strip_prefix(name)?.strip_prefix(':'))?;
        product(written)
    })
}

fn product(written: &str) -> Option<i64> {
    written
        .trim()
        .trim_end_matches([';', ','])
        .split('*')
        .map(|factor| match factor.trim() {
            "MIB" => Some(1024 * 1024),
            number => number.replace('_', "").parse().ok(),
        })
        .product()
}

#[test]
#[ignore = "needs a platform checkout in ACLOUD_PLATFORM"]
fn the_test_app_refuses_at_the_same_sizes_as_the_server() -> Result<(), Box<dyn Error>> {
    let platform = std::env::var("ACLOUD_PLATFORM")?;
    let crates = Path::new(&platform).join("crates");
    let kit = Path::new(env!("CARGO_MANIFEST_DIR")).join(KIT);
    let mut different = Vec::new();

    for ((ours, our_name), (theirs, their_name)) in SAME {
        let ours_is = size(&std::fs::read_to_string(kit.join(ours))?, our_name);
        let theirs_is = size(&std::fs::read_to_string(crates.join(theirs))?, their_name);
        if ours_is.is_none() || ours_is != theirs_is {
            different.push(format!(
                "{our_name} is {ours_is:?} in the kit, {their_name} is {theirs_is:?} in {theirs}"
            ));
        }
    }

    assert_eq!(different, Vec::<String>::new());
    Ok(())
}
