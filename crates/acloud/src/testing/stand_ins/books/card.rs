//! Just enough of vCard to answer what the server answers.

/// The value of the first line of this name, without its parameters.
pub(super) fn property(data: &str, name: &str) -> Option<String> {
    let unfolded = data.replace("\r\n ", "").replace("\n ", "");
    unfolded.lines().find_map(|line| {
        let (head, value) = line.split_once(':')?;
        let found = head.split(';').next().unwrap_or(head);
        found
            .eq_ignore_ascii_case(name)
            .then(|| value.trim().to_owned())
    })
}

pub(super) fn title(data: &str) -> String {
    property(data, "FN").unwrap_or_default()
}

pub(super) fn categories(data: &str) -> Vec<String> {
    let found = property(data, "CATEGORIES").unwrap_or_default();
    let names = found.split(',').map(str::trim);
    names
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}
