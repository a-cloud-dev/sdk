//! As in `crates/platform/src/reading.rs` of the server and its test.

pub const READING: &[(&str, &[&str])] = &[
    (
        "authorization",
        &["check", "my-actions", "grants", "accessible", "allowed"],
    ),
    ("blobs", &["get", "read"]),
    (
        "collections",
        &[
            "all",
            "entries",
            "categories",
            "objects",
            "get",
            "changes",
            "shares",
        ],
    ),
    ("config", &["get"]),
    ("directory", &["accounts", "by-address", "find", "lookup"]),
    ("files", &["get", "children", "granted", "open"]),
    ("identity", &["current", "lookup"]),
    ("live", &["read"]),
    ("log", &["write"]),
    ("mail-submission", &["identities", "submissions"]),
    ("search", &["find"]),
    ("secrets", &["is-set", "sign-jwt"]),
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
    (
        "collections",
        &[
            "apply", "create", "delete", "grant", "leave", "revoke", "update",
        ],
    ),
    ("events", &["publish"]),
    ("files", &["create", "replace", "set-preview"]),
    ("jobs", &["cancel", "enqueue"]),
    ("live", &["changed", "clear", "guard", "revert", "seed"]),
    ("mail-submission", &["cancel", "send"]),
    ("notifications", &["send", "withdraw"]),
    ("search", &["put", "remove"]),
    ("secrets", &["remove", "set"]),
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
