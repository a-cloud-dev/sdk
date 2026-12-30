//! As in `crates/platform/src/reading/tests.rs` of the server.

pub const READING: &[(&str, &[&str])] = &[
    (
        "authorization",
        &[
            "check",
            "my-actions",
            "grants",
            "accessible",
            "allowed",
            "people",
        ],
    ),
    ("blobs", &["get", "read"]),
    ("config", &["address", "get"]),
    (
        "directory",
        &[
            "accounts",
            "by-address",
            "find",
            "lookup",
            "members",
            "positions",
            "time-zones",
        ],
    ),
    (
        "files",
        &[
            "get", "children", "granted", "open", "reading", "readers", "mine", "open-for",
            "still", "picture",
        ],
    ),
    ("farewells", &["given-to", "new-owner", "things"]),
    ("identity", &["caller", "current", "lookup", "standing-of"]),
    ("live", &["read"]),
    ("log", &["write"]),
    ("mail-submission", &["identities", "submissions"]),
    ("package-files", &["get", "list", "read"]),
    ("peers", &["is-installed"]),
    ("profiles", &["allowed"]),
    ("search", &["find", "newest", "sift"]),
    ("secrets", &["is-set", "sign", "sign-jwt"]),
    ("servers", &["list"]),
    ("sql", &["query"]),
    (
        "transactions",
        &[
            "begin",
            "commit",
            "rollback",
            "savepoint",
            "release-savepoint",
            "rollback-to-savepoint",
        ],
    ),
];

pub const CHANGING: &[(&str, &[&str])] = &[
    (
        "authorization",
        &[
            "grant",
            "register",
            "register-shared",
            "revoke",
            "transfer",
            "unregister",
        ],
    ),
    (
        "blobs",
        &[
            "[method]upload.write",
            "[static]upload.create",
            "[static]upload.finish",
            "keep",
            "release",
        ],
    ),
    ("events", &["publish"]),
    (
        "farewells",
        &["hand-over", "leave", "leave-later", "settled", "unregister"],
    ),
    (
        "files",
        &["changes", "create", "replace", "replace-end", "set-preview"],
    ),
    ("jobs", &["cancel", "enqueue"]),
    (
        "live",
        &[
            "changed",
            "changed-all",
            "clear",
            "guard",
            "revert",
            "seed",
            "tell",
        ],
    ),
    ("mail-submission", &["cancel", "send"]),
    ("notifications", &["send", "withdraw"]),
    ("profiles", &["set-position"]),
    ("search", &["put", "remove"]),
    ("secrets", &["public-key", "remove", "set", "set-mine"]),
    ("sql", &["execute"]),
    ("webhooks", &["close", "open", "set-secret"]),
];

pub const DECIDED_BY_ARGUMENTS: &[(&str, &[&str])] = &[("http-client", &["send"])];

pub const PROVIDED_BY_PLUGINS: &[(&str, &[&str])] = &[
    ("assistant-tools", &["call"]),
    ("event-handler", &["handle"]),
    ("job-handler", &["handle"]),
    ("search-source", &["entries"]),
    ("webhook-handler", &["handle"]),
];

/// The cloud does not offer these yet, so it would refuse them while reading.
pub const NOT_ON_THE_CLOUD_YET: &[(&str, &[&str])] = &[("render", &["document"])];
