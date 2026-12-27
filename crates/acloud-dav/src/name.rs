use crate::xml::{Element, escape_into};

pub const DAV: &str = "DAV:";
pub const CALDAV: &str = "urn:ietf:params:xml:ns:caldav";
pub const CARDDAV: &str = "urn:ietf:params:xml:ns:carddav";

/// The name of a property, a report or a condition: its namespace and how it
/// is written in an answer, such as `d:getetag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Name {
    pub namespace: &'static str,
    pub tag: &'static str,
}

impl Name {
    pub const fn new(namespace: &'static str, tag: &'static str) -> Self {
        Self { namespace, tag }
    }

    pub fn local(&self) -> &'static str {
        self.tag
            .split_once(':')
            .map_or(self.tag, |(_, local)| local)
    }

    pub fn is(&self, element: &Element) -> bool {
        element.is(self.namespace, self.local())
    }
}

/// The properties every server knows.
pub mod names {
    use super::{DAV, Name};

    const fn dav(tag: &'static str) -> Name {
        Name::new(DAV, tag)
    }

    pub const RESOURCE_TYPE: Name = dav("d:resourcetype");
    pub const CONTENT_LENGTH: Name = dav("d:getcontentlength");
    pub const CONTENT_TYPE: Name = dav("d:getcontenttype");
    pub const ETAG: Name = dav("d:getetag");
    pub const LAST_MODIFIED: Name = dav("d:getlastmodified");
    pub const DISPLAY_NAME: Name = dav("d:displayname");
    pub const CURRENT_USER_PRINCIPAL: Name = dav("d:current-user-principal");
    pub const PRINCIPAL_URL: Name = dav("d:principal-URL");
    pub const SYNC_TOKEN: Name = dav("d:sync-token");
    pub const SUPPORTED_REPORTS: Name = dav("d:supported-report-set");
    pub const OWNER: Name = dav("d:owner");
    pub const PRIVILEGES: Name = dav("d:current-user-privilege-set");
    pub const CTAG: Name = Name::new("http://calendarserver.org/ns/", "cs:getctag");

    pub(crate) const STANDARD: [Name; 13] = [
        RESOURCE_TYPE,
        CONTENT_LENGTH,
        CONTENT_TYPE,
        ETAG,
        LAST_MODIFIED,
        DISPLAY_NAME,
        CURRENT_USER_PRINCIPAL,
        PRINCIPAL_URL,
        SYNC_TOKEN,
        SUPPORTED_REPORTS,
        OWNER,
        PRIVILEGES,
        CTAG,
    ];

    pub(crate) const UNASKED: [Name; 11] = [
        RESOURCE_TYPE,
        DISPLAY_NAME,
        CTAG,
        SYNC_TOKEN,
        SUPPORTED_REPORTS,
        PRIVILEGES,
        OWNER,
        ETAG,
        CONTENT_LENGTH,
        CONTENT_TYPE,
        LAST_MODIFIED,
    ];
}

/// The empty element of a property nobody knows, to say that it is missing.
pub(crate) fn unknown(element: &Element) -> String {
    let mut empty = format!("<{} xmlns=\"", element.name);
    escape_into(&mut empty, &element.ns);
    empty.push_str("\"/>");
    empty
}
