use super::{Listing, Translated};
use crate::{Result, messages};

const DEFAULT: &str = "en";
const NAME: usize = 40;
const SUMMARY: usize = 120;
const DESCRIPTION: usize = 4000;
const LINE: usize = 200;
const ALT: usize = 120;

fn is_language(code: &str) -> bool {
    code.len() == 2 && code.bytes().all(|b| b.is_ascii_lowercase())
}

fn filled(field: &str, text: &str, limit: usize) -> Result<()> {
    if text.trim().is_empty() {
        return Err(messages::listing_text_missing(field));
    }
    if text.chars().count() > limit {
        return Err(messages::listing_text_too_long(field, limit));
    }
    Ok(())
}

fn translated(field: &str, found: &Translated, languages: &[&String], limit: usize) -> Result<()> {
    if let Some(code) = found.keys().find(|code| !languages.contains(code)) {
        return Err(messages::listing_text_missing(&format!("names.{code}")));
    }
    for code in languages {
        let text = found.get(*code).map_or("", String::as_str);
        filled(&format!("{field}.{code}"), text, limit)?;
    }
    Ok(())
}

fn languages(listing: &Listing) -> Result<Vec<&String>> {
    if !listing.names.contains_key(DEFAULT) {
        return Err(messages::listing_text_missing("names.en"));
    }
    match listing.names.keys().find(|code| !is_language(code)) {
        Some(code) => Err(messages::listing_language(code)),
        None => Ok(listing.names.keys().collect()),
    }
}

fn is_date(date: &str) -> bool {
    let parts: Vec<&str> = date.split('-').collect();
    let number = |text: &str, length: usize| {
        (text.len() == length)
            .then(|| text.parse::<u32>().ok())
            .flatten()
    };
    matches!(parts.as_slice(), [year, month, day]
        if number(year, 4).is_some()
            && number(month, 2).is_some_and(|m| (1..=12).contains(&m))
            && number(day, 2).is_some_and(|d| (1..=31).contains(&d)))
}

fn changelog(listing: &Listing, languages: &[&String], version: &str) -> Result<()> {
    if !listing.changelog.iter().any(|c| c.version == version) {
        return Err(messages::changelog_missing(version));
    }
    for change in &listing.changelog {
        if !is_date(&change.date) {
            return Err(messages::changelog_date(&change.version));
        }
        for code in languages {
            let lines = change.entries.get(*code).map_or(&[][..], Vec::as_slice);
            let field = format!("changelog {} entries.{code}", change.version);
            if lines.is_empty() {
                return Err(messages::listing_text_missing(&field));
            }
            for line in lines {
                filled(&field, line, LINE)?;
            }
        }
    }
    Ok(())
}

fn category(name: &str) -> Result<()> {
    let is_word =
        (1..=32).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'-');
    if is_word {
        Ok(())
    } else {
        Err(messages::listing_category(name))
    }
}

pub(super) fn check(listing: &Listing, version: &str) -> Result<()> {
    category(&listing.category)?;
    let languages = languages(listing)?;
    translated("names", &listing.names, &languages, NAME)?;
    translated("summaries", &listing.summaries, &languages, SUMMARY)?;
    translated(
        "descriptions",
        &listing.descriptions,
        &languages,
        DESCRIPTION,
    )?;
    for shot in &listing.screenshots {
        let field = format!("alt of {}", shot.file);
        translated(&field, &shot.alt, &languages, ALT)?;
    }
    changelog(listing, &languages, version)
}
