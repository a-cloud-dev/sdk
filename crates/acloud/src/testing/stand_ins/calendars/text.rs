//! Just enough of iCalendar and vCard to answer what the server answers.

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

pub(super) fn component(data: &str) -> String {
    let found = ["VEVENT", "VTODO", "VJOURNAL", "VCARD"]
        .into_iter()
        .find(|name| data.contains(&format!("BEGIN:{name}")));
    found.unwrap_or("VCALENDAR").to_owned()
}

pub(super) fn title(data: &str) -> String {
    let named = property(data, "SUMMARY").or_else(|| property(data, "FN"));
    named.unwrap_or_default()
}

pub(super) fn categories(data: &str) -> Vec<String> {
    let found = property(data, "CATEGORIES").unwrap_or_default();
    let names = found.split(',').map(str::trim);
    names
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

fn days_before(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let shifted = (month + 9) % 12;
    let of_year = (153 * shifted + 2) / 5 + day - 1;
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
}

/// Seconds since 1970 of `20270301T090000Z` or `20270301`, read as UTC.
fn seconds(written: &str) -> Option<i64> {
    let number = |from: usize, to: usize| written.get(from..to)?.parse::<i64>().ok();
    let days = days_before(number(0, 4)?, number(4, 6)?, number(6, 8)?);
    let of_day = match written.len() {
        8 => 0,
        _ => number(9, 11)? * 3600 + number(11, 13)? * 60 + number(13, 15)?,
    };
    Some(days * 86_400 + of_day)
}

/// The text behind the time zones, which have a `DTSTART` of their own.
fn without_zones(data: &str) -> &str {
    let after = data.rsplit_once("END:VTIMEZONE");
    after.map_or(data, |(_, rest)| rest)
}

/// When it starts and ends, if it takes place at a time.
pub(super) fn span(data: &str) -> Option<(i64, i64)> {
    let data = without_zones(data);
    let start = seconds(&property(data, "DTSTART")?)?;
    let end = property(data, "DTEND").and_then(|end| seconds(&end));
    Some((start, end.unwrap_or(start)))
}
