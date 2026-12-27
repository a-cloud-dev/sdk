use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};

const SEGMENT: AsciiSet = NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// Appends one part of an address, percent encoded.
pub fn encode(out: &mut String, segment: &str) {
    out.extend(utf8_percent_encode(segment, &SEGMENT));
}

/// The address of the person with this account.
pub fn principal(account: &str) -> String {
    let mut href = String::from("/remote.php/dav/principals/users/");
    encode(&mut href, account);
    href.push('/');
    href
}

pub(crate) fn parts(root: &str, path: &str) -> Option<Vec<String>> {
    let rest = path.strip_prefix(root)?;
    Some(
        rest.split('/')
            .filter(|part| !part.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

/// The parts of an address a program wrote, with or without its host.
pub(crate) fn parts_of_href(root: &str, href: &str) -> Option<Vec<String>> {
    let path = match href.split_once("://") {
        Some((_, rest)) => &rest[rest.find('/')?..],
        None => href,
    };
    let rest = path.strip_prefix(root)?;
    rest.split('/')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let decoded = percent_decode_str(part).decode_utf8().ok()?;
            Some(decoded.into_owned())
        })
        .collect()
}
