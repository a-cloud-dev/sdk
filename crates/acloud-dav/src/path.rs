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

/// Whether this can be the name of a folder or a file. The one rule for every
/// address a program sends.
fn is_name(part: &str) -> bool {
    !matches!(part, "." | "..")
        && !part
            .chars()
            .any(|c| c == '/' || c == '\\' || c.is_control())
}

/// The names in a path the server has already decoded.
pub(crate) fn parts(root: &str, path: &str) -> Option<Vec<String>> {
    let rest = path.strip_prefix(root)?;
    rest.split('/')
        .filter(|part| !part.is_empty())
        .map(|part| is_name(part).then(|| part.to_owned()))
        .collect()
}

fn without_host(address: &str) -> Option<&str> {
    match address.split_once("://") {
        Some((_, rest)) => Some(&rest[rest.find('/')?..]),
        None => Some(address),
    }
}

/// The names in the `Destination` of a request, which the server has checked and
/// decoded like the path.
pub(crate) fn parts_of_destination(root: &str, destination: &str) -> Option<Vec<String>> {
    parts(root, without_host(destination)?)
}

/// The names in an address a program wrote into a body.
pub(crate) fn parts_of_href(root: &str, href: &str) -> Option<Vec<String>> {
    let rest = without_host(href)?.strip_prefix(root)?;
    rest.split('/')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let decoded = percent_decode_str(part).decode_utf8().ok()?;
            is_name(&decoded).then(|| decoded.into_owned())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{parts, parts_of_destination, parts_of_href};

    const ROOT: &str = "/remote.php/dav/notes/";

    fn owned(names: &[&str]) -> Option<Vec<String>> {
        Some(names.iter().map(|name| (*name).to_owned()).collect())
    }

    #[test]
    fn what_the_server_decoded_is_not_decoded_again() {
        let path = "/remote.php/dav/notes/1/100%40%252F%2E%2E";
        let kept = owned(&["1", "100%40%252F%2E%2E"]);

        assert_eq!(parts(ROOT, path), kept);
        assert_eq!(parts_of_destination(ROOT, path), kept);
        assert_eq!(
            parts_of_destination(ROOT, &format!("https://cloud.test{path}")),
            kept
        );
    }

    #[test]
    fn an_address_out_of_a_body_is_decoded() {
        let href = "/remote.php/dav/notes/1/a%20b%2540";

        assert_eq!(parts_of_href(ROOT, href), owned(&["1", "a b%40"]));
    }

    #[test]
    fn no_address_names_a_slash_a_control_character_or_the_folder_above() {
        for name in ["..", ".", "a\\b", "a\0b", "a\nb"] {
            let path = format!("{ROOT}1/{name}");
            assert_eq!(parts(ROOT, &path), None, "{name:?}");
            assert_eq!(parts_of_destination(ROOT, &path), None, "{name:?}");
        }
        for name in ["%2E%2E", "%2e", "a%2Fb", "a%5Cb", "a%00b"] {
            let href = format!("{ROOT}1/{name}");
            assert_eq!(parts_of_href(ROOT, &href), None, "{name}");
        }
    }
}
