/// What a person asks for, and the status both answer with.
pub const ASKED: &[(&str, u16)] = &[
    ("register-and-ask", 204),
    ("an-id-of-201-bytes", 422),
    ("share-nothing", 422),
    ("share-more-than-held", 403),
    ("shared-by-nobody", 409),
    ("the-last-who-may-share", 409),
    ("revoke-what-is-not-there", 403),
    ("shares-without-a-right", 403),
    ("who-may-without-a-right", 404),
    ("who-may-do-the-unknown", 422),
    ("actions-of-an-unknown-kind", 422),
    ("a-title-of-301-bytes", 429),
    ("1001-things-at-once", 429),
    ("1-mib-at-once", 429),
    ("quotes-count-twice", 429),
    ("an-undeclared-job", 422),
    ("an-undeclared-event", 422),
    ("fetch-another-port", 403),
    ("fetch-with-a-user-name", 422),
    ("a-file-without-a-name", 422),
    ("cancel-a-key-of-201-bytes", 422),
    ("withdraw-an-id-of-201-bytes", 422),
    ("sift-101-entries", 429),
    ("sift-without-a-word", 422),
];

/// What a job asks for, without a person.
pub const QUEUED: &[(&str, u16)] = &[
    ("job-unregisters", 403),
    ("job-reads-shares", 403),
    ("job-searches", 403),
    ("job-searches-the-newest", 403),
    ("job-finds-people", 403),
    ("job-reads-a-group", 403),
    ("job-enters-a-room", 403),
];
