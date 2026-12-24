//! As in `crates/platform/src/reading.rs` of the server and its test.

pub const READING: &[(&str, &[&str])] = &[
    (
        "authorization",
        &["check", "my-actions", "grants", "accessible", "allowed"],
    ),
    ("blobs", &["get", "read"]),
    ("calls", &["available", "active"]),
    (
        "chat",
        &[
            "rooms",
            "summaries",
            "open",
            "read",
            "events",
            "find",
            "changes-since",
            "who-types",
            "open-media",
        ],
    ),
    (
        "collections",
        &[
            "all",
            "entries",
            "categories",
            "objects",
            "get",
            "between",
            "changes",
            "shares",
        ],
    ),
    ("config", &["get"]),
    ("directory", &["find", "lookup"]),
    ("files", &["get", "children", "granted", "open"]),
    ("identity", &["current", "lookup"]),
    ("live", &["read"]),
    ("log", &["write"]),
    (
        "mail",
        &[
            "mailboxes",
            "labels",
            "threads",
            "thread-headers",
            "messages",
            "display",
            "open-part",
            "source",
            "recent-people",
            "changes-since",
        ],
    ),
    (
        "mail-delivery",
        &["get-rules", "get-vacation", "get-signature"],
    ),
    ("mail-submission", &["identities", "submissions"]),
    (
        "scheduling",
        &["invitations", "addresses", "my-addresses", "free-busy"],
    ),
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
    ("calls", &["leave"]),
    (
        "chat",
        &[
            "change-membership",
            "create",
            "edit",
            "join",
            "leave",
            "mark-read",
            "react",
            "redact",
            "send",
            "set-notify",
            "set-role",
            "set-room",
            "set-typing",
        ],
    ),
    (
        "collections",
        &[
            "apply",
            "apply-quietly",
            "create",
            "delete",
            "grant",
            "leave",
            "revoke",
            "update",
        ],
    ),
    ("events", &["publish"]),
    ("files", &["create", "replace"]),
    ("jobs", &["cancel", "enqueue"]),
    (
        "live",
        &["changed", "clear", "guard", "revert", "seed", "tell"],
    ),
    (
        "mail",
        &[
            "create-mailbox",
            "delete-mailbox",
            "mark",
            "move-to",
            "remove",
            "rename-mailbox",
        ],
    ),
    (
        "mail-delivery",
        &["set-rules", "set-signature", "set-vacation"],
    ),
    ("mail-submission", &["cancel", "save-draft", "send"]),
    ("notifications", &["send", "withdraw"]),
    ("scheduling", &["respond"]),
    ("search", &["put", "remove"]),
    ("secrets", &["remove", "set"]),
    ("sql", &["execute"]),
    ("webhooks", &["close", "open", "set-secret"]),
];

pub const DECIDED_BY_ARGUMENTS: &[(&str, &[&str])] = &[("http-client", &["send"])];

pub const PROVIDED_BY_PLUGINS: &[(&str, &[&str])] = &[
    ("alarm-handler", &["handle"]),
    ("assistant-tools", &["call"]),
    ("event-handler", &["handle"]),
    ("job-handler", &["handle"]),
    ("search-source", &["entries"]),
    ("webhook-handler", &["handle"]),
];

/// The cloud changes with these, and the kit cannot call them yet.
pub const NOT_IN_THE_KIT: &[&str] = &["set-preview"];

/// The cloud does not offer these yet, so it would refuse them while reading.
pub const NOT_ON_THE_CLOUD_YET: &[(&str, &[&str])] = &[("render", &["document"])];
