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
        ("core/src/capabilities/channel/mod.rs", "MAX_SNAPSHOT_BYTES"),
    ),
    (
        ("sharing/live.rs", "INLINE_STATE"),
        ("platform/src/live.rs", "INLINE_STATE"),
    ),
    (
        ("host/measure.rs", "MOST"),
        ("runtime/src/limits.rs", "max_value_bytes"),
    ),
    (
        ("testing/stand_ins/limits.rs", "READ"),
        ("core/src/capabilities/blobs.rs", "MAX_READ"),
    ),
    (
        ("testing/stand_ins/limits.rs", "BLOB"),
        ("core/src/capabilities/blobs.rs", "MAX_UPLOAD_BYTES"),
    ),
    (
        ("testing/stand_ins/limits.rs", "MEDIA_TYPE"),
        ("core/src/capabilities/blobs.rs", "MAX_MEDIA_TYPE"),
    ),
    (
        ("testing/stand_ins/limits.rs", "TITLE"),
        ("core/src/capabilities/notices.rs", "MAX_TITLE"),
    ),
    (
        ("testing/stand_ins/limits.rs", "PATH"),
        ("core/src/capabilities/notices.rs", "MAX_PATH"),
    ),
    (
        ("testing/stand_ins/limits.rs", "ARGUMENTS"),
        ("core/src/capabilities/notices.rs", "MAX_ARGUMENTS"),
    ),
    (
        ("testing/stand_ins/limits.rs", "RECIPIENTS"),
        ("core/src/capabilities/notices.rs", "MAX_RECIPIENTS"),
    ),
    (
        ("testing/stand_ins/limits.rs", "SUBJECTS"),
        ("core/src/capabilities/notices.rs", "MAX_SUBJECTS"),
    ),
    (
        ("testing/stand_ins/limits.rs", "TEXT"),
        ("core/src/capabilities/indexing.rs", "MAX_TEXT"),
    ),
    (
        ("testing/stand_ins/limits.rs", "EFFECTS"),
        ("core/src/capabilities/transaction.rs", "MAX_EFFECTS"),
    ),
    (
        ("testing/stand_ins/limits.rs", "EFFECT_BYTES"),
        ("core/src/capabilities/transaction.rs", "MAX_EFFECT_BYTES"),
    ),
    (
        ("testing/stand_ins/limits.rs", "LOOKUP"),
        ("core/src/capabilities/directory.rs", "MAX_LOOKUP"),
    ),
    (
        ("testing/stand_ins/limits.rs", "DIRECTORY_TEXT"),
        ("core/src/capabilities/directory.rs", "MAX_TEXT"),
    ),
    (
        ("testing/stand_ins/limits.rs", "FOUND"),
        ("core/src/capabilities/directory.rs", "MAX_FOUND"),
    ),
    (
        ("testing/stand_ins/limits.rs", "ASKED_PEOPLE"),
        ("core/src/capabilities/identity.rs", "MAX_LOOKUP"),
    ),
    (
        ("testing/stand_ins/outside.rs", "MAX_VALUE"),
        ("core/src/capabilities/secrets.rs", "MAX_VALUE"),
    ),
    (
        ("testing/stand_ins/outside.rs", "MAX_SECRETS"),
        ("core/src/capabilities/secrets.rs", "MAX_SECRETS"),
    ),
    (
        ("testing/stand_ins/mail/serve.rs", "MAX_ATTACHED"),
        ("core/src/capabilities/mail/drafts.rs", "MAX_ATTACHED"),
    ),
    (
        ("testing/stand_ins/chat/serve.rs", "MAX_AVATAR"),
        ("core/src/capabilities/chat/manage.rs", "MOST_AVATAR"),
    ),
];

/// The value of `name` in a file: a product of numbers and `MIB`.
fn size(source: &str, name: &str) -> Option<i64> {
    let written = source.lines().find_map(|line| {
        let line = line.trim();
        let constant = line
            .split_once("const ")
            .and_then(|(_, rest)| rest.strip_prefix(name)?.strip_prefix(':'))
            .and_then(|rest| rest.split_once('=').map(|(_, value)| value));
        constant.or_else(|| line.strip_prefix(name)?.strip_prefix(':'))
    })?;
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
